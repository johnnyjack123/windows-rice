import { afterEach, describe, expect, it } from 'vitest';
import { flushSync } from 'svelte';
import type { Transport } from '$backend/transport';
import { i18n } from '$i18n/i18n.svelte';
import { syncTrayLabels } from './tray.svelte';

describe('syncTrayLabels', () => {
  afterEach(() => {
    i18n.apply('de');
  });

  it('sends the menu texts now and after a language change', () => {
    i18n.apply('de');
    const calls: Array<[string, unknown]> = [];
    const transport = {
      invoke: (command: string, args?: unknown) => {
        calls.push([command, args]);
        return Promise.resolve(undefined);
      },
    } as unknown as Transport;

    const stop = syncTrayLabels(transport);
    flushSync();
    expect(calls).toEqual([['app_tray_labels', { controlCenter: 'Kontrollzentrum', settings: 'Einstellungen', quit: 'rice beenden' }]]);

    i18n.apply('en');
    flushSync();
    expect(calls.at(-1)).toEqual(['app_tray_labels', { controlCenter: 'Control centre', settings: 'Settings', quit: 'Quit rice' }]);

    stop();
    i18n.apply('de');
    flushSync();
    expect(calls).toHaveLength(2);
  });
});
