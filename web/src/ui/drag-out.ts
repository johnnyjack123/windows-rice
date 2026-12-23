import type { Action } from 'svelte/action';

/** Pointer travel (px) after which a press turns into a drag out of rice. */
export const DRAG_SLOP = 6;
/** The click that may follow a native drag is swallowed for this long (ms). */
const CLICK_GUARD_MS = 600;

/**
 * Starts a native drag (a file out of rice into Explorer, a chat, a mail)
 * once the pointer moved a few pixels with the button held. A press without
 * travel stays a click. `start` asks the backend, which takes over the mouse
 * until the drop; null makes the element a plain button again.
 *
 * @param node - Element the drag starts on.
 * @param start - Starts the native drag; null = not draggable.
 * @returns Svelte action lifecycle.
 */
export const dragOut: Action<HTMLElement, (() => Promise<void>) | null> = (node, start) => {
  let current = start;
  let origin: { x: number; y: number } | null = null;
  let guardUntil = 0;

  const down = (e: PointerEvent): void => {
    origin = e.button === 0 && e.pointerType === 'mouse' && current ? { x: e.clientX, y: e.clientY } : null;
  };
  const move = (e: PointerEvent): void => {
    if (!origin || !current) {
      return;
    }
    if ((e.buttons & 1) === 0) {
      origin = null;
      return;
    }
    if (Math.hypot(e.clientX - origin.x, e.clientY - origin.y) < DRAG_SLOP) {
      return;
    }
    origin = null;
    guardUntil = performance.now() + CLICK_GUARD_MS;
    void current().catch(() => undefined);
  };
  const reset = (): void => {
    origin = null;
  };
  const click = (e: MouseEvent): void => {
    if (performance.now() < guardUntil) {
      e.preventDefault();
      e.stopImmediatePropagation();
    }
  };
  // The page's own image and text dragging would compete with the native one.
  const block = (e: DragEvent): void => {
    if (current) {
      e.preventDefault();
    }
  };

  node.addEventListener('pointerdown', down);
  node.addEventListener('pointermove', move);
  node.addEventListener('pointerup', reset);
  node.addEventListener('pointercancel', reset);
  node.addEventListener('click', click, true);
  node.addEventListener('dragstart', block);
  return {
    update(next) {
      current = next;
    },
    destroy() {
      node.removeEventListener('pointerdown', down);
      node.removeEventListener('pointermove', move);
      node.removeEventListener('pointerup', reset);
      node.removeEventListener('pointercancel', reset);
      node.removeEventListener('click', click, true);
      node.removeEventListener('dragstart', block);
    },
  };
};
