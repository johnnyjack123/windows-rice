// rice: coding-agent bridge. Written by rice (Settings → Coding agents) and removed there again.
// When OpenCode asks for permission, the question also appears in rice's island; whoever answers
// first wins. OpenCode only asks for what its permission rules mark as "ask".
import { spawn } from "node:child_process";

const RICE = __RICE_EXE__;
const DECISIONS = { allow: "once", deny: "reject" };

/**
 * Runs `rice.exe --agent-hook opencode` with one message and resolves with its answer
 * ("allow", "deny", "terminal", or "" when rice is not there). Aborting ends the hook,
 * which takes the question off the island.
 */
function ask(message, signal) {
  return new Promise((resolve) => {
    let out = "";
    let child;
    try {
      child = spawn(RICE, ["--agent-hook", "opencode"], { windowsHide: true, stdio: ["pipe", "pipe", "ignore"] });
    } catch {
      resolve("");
      return;
    }
    child.stdout.setEncoding("utf8").on("data", (chunk) => {
      out += chunk;
    });
    child.on("error", () => resolve(""));
    child.on("close", () => resolve(out.trim()));
    signal?.addEventListener("abort", () => child.kill(), { once: true });
    child.stdin.on("error", () => {});
    child.stdin.end(JSON.stringify(message));
  });
}

export default {
  id: "rice",
  async setup(ctx) {
    const stop = new AbortController();
    /** Questions shown in rice: request id → { sessionID, abort }. */
    const open = new Map();
    /** Tool calls about to run: call id → { tool, input }, for a readable question. */
    const calls = new Map();
    const folder = (event) => event.location?.directory ?? ctx.location?.directory ?? "";
    const withdraw = (id) => {
      const entry = open.get(id);
      if (entry) {
        open.delete(id);
        entry.abort.abort();
      }
    };

    await ctx.tool.hook("execute.before", (event) => {
      calls.set(event.id, { tool: event.tool, input: event.input });
    });
    await ctx.tool.hook("execute.after", (event) => {
      calls.delete(event.id);
    });

    const listen = async () => {
      const types = ["permission.asked", "permission.replied", "session.idle", "session.execution.interrupted"];
      for await (const event of ctx.event.subscribe({ types, signal: stop.signal })) {
        const data = event.data ?? {};
        if (event.type === "permission.asked") {
          const abort = new AbortController();
          open.set(data.id, { sessionID: data.sessionID, abort });
          const call = data.source ? calls.get(data.source.id) : undefined;
          const message = {
            event: "permission",
            session: data.sessionID,
            cwd: folder(event),
            tool: call?.tool ?? data.action,
            input: call?.input ?? { resources: data.resources },
          };
          void ask(message, abort.signal).then((answer) => {
            if (!open.has(data.id)) {
              return;
            }
            open.delete(data.id);
            const decision = DECISIONS[answer];
            // No decision ("terminal", rice not running): OpenCode's own prompt stays.
            if (decision) {
              ctx.permission.reply({ sessionID: data.sessionID, requestID: data.id, decision }).catch(() => {});
            }
          });
        } else if (event.type === "permission.replied") {
          withdraw(data.requestID);
        } else {
          for (const [id, entry] of open) {
            if (entry.sessionID === data.sessionID) {
              withdraw(id);
            }
          }
          if (event.type === "session.idle") {
            void ask({ event: "status", session: data.sessionID, cwd: folder(event), state: "done" });
          }
        }
      }
    };
    listen().catch(() => {});

    return () => {
      stop.abort();
      for (const id of [...open.keys()]) {
        withdraw(id);
      }
    };
  },
};
