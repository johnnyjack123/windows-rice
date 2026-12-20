// rice: coding-agent bridge. Written by rice (Settings → Coding agents) and removed there again.
// Pi runs every tool without asking. With this extension it asks before commands and file changes,
// in rice's island and in the terminal at once; whoever answers first wins. While rice is not
// running, Pi works as before, without asking.
import { spawn } from "node:child_process";

const RICE: string = __RICE_EXE__;
/** Tools that change something; reading stays free, as in Pi itself. */
const GATED = new Set(["bash", "powershell", "edit", "write"]);
/** The terminal question waits this long, so it does not flash up when rice is not running. */
const TERMINAL_DELAY_MS = 300;
const CHOICES = { allow: "Allow", always: "Allow for this session", deny: "Deny" };

/**
 * Runs `rice.exe --agent-hook pi` with one message and resolves with its answer
 * ("allow", "deny", "terminal", or "" when rice is not there). Aborting ends the hook,
 * which takes the question off the island.
 */
function ask(message: object, signal?: AbortSignal): Promise<string> {
  return new Promise((resolve) => {
    let out = "";
    let child: ReturnType<typeof spawn>;
    try {
      child = spawn(RICE, ["--agent-hook", "pi"], { windowsHide: true, stdio: ["pipe", "pipe", "ignore"] });
    } catch {
      resolve("");
      return;
    }
    child.stdout?.setEncoding("utf8").on("data", (chunk: string) => {
      out += chunk;
    });
    child.on("error", () => resolve(""));
    child.on("close", () => resolve(out.trim()));
    signal?.addEventListener("abort", () => child.kill(), { once: true });
    child.stdin?.on("error", () => {});
    child.stdin?.end(JSON.stringify(message));
  });
}

export default function rice(pi: any): void {
  /** Tools allowed for the rest of the session in the terminal. */
  const always = new Set<string>();

  pi.on("session_start", () => {
    always.clear();
  });

  pi.on("tool_call", async (event: any, ctx: any) => {
    if (!GATED.has(event.toolName) || always.has(event.toolName)) {
      return undefined;
    }
    const toRice = new AbortController();
    const inTerminal = new AbortController();
    let timer: ReturnType<typeof setTimeout> | undefined;
    const answer = await new Promise<string>((resolve) => {
      let done = false;
      const settle = (value: string): void => {
        if (!done) {
          done = true;
          resolve(value);
        }
      };
      const askTerminal = (): void => {
        clearTimeout(timer);
        if (done || !ctx.hasUI || inTerminal.signal.aborted) {
          return;
        }
        ctx.ui
          .select(`Allow ${event.toolName}?`, [CHOICES.allow, CHOICES.always, CHOICES.deny], { signal: inTerminal.signal })
          .then((choice: string | undefined) => {
            settle(choice === CHOICES.allow ? "allow" : choice === CHOICES.always ? "always" : "deny");
          })
          .catch(() => {});
      };
      const message = {
        event: "permission",
        session: ctx.sessionManager.getSessionId(),
        cwd: ctx.cwd,
        tool: event.toolName,
        input: event.input,
      };
      void ask(message, toRice.signal).then((reply) => {
        if (reply === "allow" || reply === "deny") {
          settle(reply);
        } else if (reply === "terminal" && ctx.hasUI) {
          // The user chose the terminal in rice: the question there decides.
          askTerminal();
        } else {
          // rice is not running (or there is no terminal to ask in): Pi's own behaviour.
          settle("allow");
        }
      });
      timer = setTimeout(askTerminal, TERMINAL_DELAY_MS);
      ctx.signal?.addEventListener("abort", () => settle("deny"), { once: true });
    });
    clearTimeout(timer);
    toRice.abort();
    inTerminal.abort();
    if (answer === "always") {
      always.add(event.toolName);
      return undefined;
    }
    return answer === "allow" ? undefined : { block: true, reason: "The user denied this." };
  });

  pi.on("agent_settled", (event: any, ctx: any) => {
    if (event?.aborted) {
      return;
    }
    void ask({ event: "status", session: ctx.sessionManager.getSessionId(), cwd: ctx.cwd, state: "done" });
  });
}
