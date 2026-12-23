import type { Transport } from '$backend/transport';
import { i18n } from '$i18n/i18n.svelte';

/**
 * Keeps the tray icon's menu in the island's language: sends its texts now
 * and again whenever the language changes. The backend has no texts of its own.
 *
 * @param transport - Backend of the island window.
 * @returns Stops following the language.
 */
export function syncTrayLabels(transport: Transport): () => void {
  return $effect.root(() => {
    $effect(() => {
      const { controlCenter, settings, quit } = i18n.m.tray;
      transport.invoke('app_tray_labels', { controlCenter, settings, quit }).catch((error: unknown) => {
        console.warn('[tray] labels failed', error);
      });
    });
  });
}
