/**
 * Headless smoke test: mounts the real windows against the simulated backend
 * and drives every feature. It catches runtime errors, not visual problems —
 * appearance is reviewed by hand in the lab and the gallery.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { flushSync, mount, tick, unmount } from 'svelte';
import { createBackend } from '$backend/index';
import { ThemeEngine } from '$design/engine.svelte';
import { CONTROLS, PILL } from '$design/editor';
import { BUILTIN_THEMES } from '$design/themes/registry';
import type { IslandContext } from '$island/context.svelte';
import IslandApp from '$island/IslandApp.svelte';
import BreakApp from '$break/BreakApp.svelte';
import LabApp from '$lab/LabApp.svelte';
import SettingsApp from '$settings/SettingsApp.svelte';
import GalleryApp from './gallery/GalleryApp.svelte';
import { ISLAND_STORES } from './entries/boot';
import { i18n } from '$i18n/i18n.svelte';

const settle = async (ms = 50): Promise<void> => {
  await tick();
  await new Promise((r) => setTimeout(r, ms));
  flushSync();
};

let errors: unknown[] = [];

beforeEach(() => {
  errors = [];
  vi.spyOn(console, 'error').mockImplementation((...args) => errors.push(args));
  vi.spyOn(console, 'warn').mockImplementation((...args) => errors.push(args));
  window.addEventListener('error', (e) => errors.push(e.error ?? e.message));
  localStorage.clear();
});

afterEach(() => {
  vi.restoreAllMocks();
  document.body.innerHTML = '';
});

async function boot() {
  const backend = createBackend();
  await backend.init(ISLAND_STORES);
  const engine = new ThemeEngine(backend);
  engine.connect();
  return { backend, engine };
}

describe('island', () => {
  it('runs every activity, section and page without errors', async () => {
    const { backend, engine } = await boot();
    const mock = backend.mock!;
    let ctx: IslandContext | null = null;
    const app = mount(IslandApp, { target: document.body, props: { backend, engine, onready: (c) => (ctx = c) } });
    await settle();
    expect(ctx).not.toBeNull();
    const c = ctx!;

    // Activities
    mock.debug.pushNotification();
    mock.debug.changeVolume(-0.2);
    mock.debug.changeBrightness(0.1);
    mock.debug.toggleCharging();
    mock.debug.addSoonEvent();
    c.timers.start(60_000, 'Tee');
    c.timers.toggleStopwatch();
    c.timers.lap();
    mock.debug.nextTrack();
    mock.debug.togglePlay();
    await settle(120);
    expect(c.registry.active.length).toBeGreaterThan(0);
    c.controller.pointerEnter();
    c.controller.pointerLeave();

    // Auto-hide: a window overlaps, the island hides, the panel overrides it.
    for (const id of ['notification', 'osd', 'charging', 'event']) {
      c.registry.hide(id);
    }
    mock.debug.setOccluded(true);
    await settle();
    expect(c.controller.hidden).toBe(true);
    c.controller.expand('notifications');
    await settle();
    expect(c.controller.hidden).toBe(false);

    // Every section and drill-in page
    for (const section of ['notifications', 'calendar', 'tasks', 'timers', 'clipboard', 'system']) {
      c.panel.section = section;
      await settle();
    }
    // Drill-in pages; their footer hands off to the Windows settings.
    const opened: string[] = [];
    const offShell = mock.onShellOpen.on((target) => opened.push(target));
    for (const page of ['wifi', 'bluetooth'] as const) {
      c.panel.page = page;
      await settle();
      document.querySelector<HTMLButtonElement>(`[data-page="${page}"].is-current .detail-foot .btn`)?.click();
      await settle();
    }
    offShell();
    expect(opened).toEqual(['ms-settings:network-wifi', 'ms-settings:bluetooth']);
    c.panel.page = 'home';
    await settle();
    document.querySelectorAll<HTMLButtonElement>('.tile__toggle, .tile--small, .seg__btn, .day, .chip, .check').forEach((b) => b.click());
    await settle();

    // Second pill: hovering it opens its quick actions, leaving closes them.
    mock.debug.setOccluded(false);
    c.controller.collapse();
    await settle(700);
    expect(c.controller.bubbleId).not.toBeNull();
    c.controller.pointerEnter('bubble');
    await settle(520);
    expect(c.controller.bubbleExpanded).toBe(true);
    document.querySelectorAll<HTMLButtonElement>('.bubble-content .qa-btn').forEach((b) => b.click());
    c.controller.pointerLeave('bubble');
    await settle(320);
    expect(c.controller.bubbleExpanded).toBe(false);

    // Pomodoro tab: start, settings face, steppers and switches, stop.
    c.controller.expand('timers');
    await settle();
    [...document.querySelectorAll<HTMLButtonElement>('.timers-mode .seg__btn')].at(-1)?.click();
    await settle();
    document.querySelector<HTMLButtonElement>('.pomo__buttons .btn--filled')?.click();
    await settle();
    expect(c.pomodoro.state.status).toBe('running');
    expect(c.registry.has('pomodoro')).toBe(true);
    document.querySelector<HTMLButtonElement>('.pomo__settings')?.click();
    await settle();
    document.querySelectorAll<HTMLButtonElement>('.pomo-settings .stepper .icon-btn, .pomo-settings .switch, .pomo-settings .seg__btn').forEach((b) => b.click());
    await settle();
    c.pomodoro.skip();
    await settle();
    c.pomodoro.stop();
    await settle();
    expect(c.registry.has('pomodoro')).toBe(false);

    // Alarm rings and is dismissed
    c.timers.ringNow({ id: 'x', time: '07:00', label: 'Test', days: [], enabled: true });
    await settle();
    expect(c.registry.has('alarm')).toBe(true);
    c.timers.snooze();
    c.controller.collapse();
    await settle();

    // Clipboard: a fresh screenshot shows in the island; a tap there opens its tab, copying moves an entry up.
    mock.debug.screenshot();
    await settle();
    expect(c.registry.has('screenshot')).toBe(true);
    expect(document.querySelector('.shot-view')).not.toBeNull();
    c.controller.expand('clipboard');
    await settle(300);
    expect(c.ui.clipboardTab).toBe('screenshots');
    expect(document.querySelectorAll('.shot').length).toBeGreaterThan(0);
    document.querySelector<HTMLButtonElement>('.shot__main')?.click();
    await settle();
    [...document.querySelectorAll<HTMLButtonElement>('.clip-mode .seg__btn')][0]?.click();
    mock.debug.copy();
    await settle(120);
    const second = backend.clipboard.entries[1]!;
    document.querySelectorAll<HTMLButtonElement>('.clip__main')[1]?.click();
    await settle(120);
    expect(backend.clipboard.entries[0]?.id).toBe(second.id);
    expect(document.querySelector('.clip__meta.is-copied')).not.toBeNull();
    document.querySelector<HTMLButtonElement>('.clip__remove')?.click();
    await settle();
    await backend.settings.patch({ clipboard: { history: false } });
    await settle(300);
    expect(backend.clipboard.entries).toEqual([]);
    expect(document.querySelector('.clip-mode ~ .empty')).not.toBeNull();
    await backend.settings.patch({ clipboard: { history: true } });
    c.controller.collapse();
    await settle();

    // Launcher: the hotkey opens it, typing filters, Enter starts the app, a command switches to the panel.
    mock.debug.launcherHotkey();
    await settle(300);
    expect(c.controller.view).toBe('launcher');
    const field = document.querySelector<HTMLInputElement>('.launcher__field input')!;
    expect(document.activeElement).toBe(field);
    expect(document.querySelectorAll('.launcher__row').length).toBeGreaterThan(0);
    field.value = 'thund';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    await settle(80);
    expect(document.querySelector('.launcher__row.is-selected .launcher__name')?.textContent).toBe('Thunderbird');
    field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    await settle();
    expect(c.controller.expanded).toBe(false);
    c.controller.openLauncher();
    await settle(300);
    field.value = i18n.m.launcher.commands.controlCenter;
    field.dispatchEvent(new Event('input', { bubbles: true }));
    await settle();
    document.querySelector<HTMLElement>('.launcher__row.is-selected')?.click();
    await settle();
    expect(c.controller.view).toBe('panel');
    c.controller.collapse();
    await settle();

    unmount(app);
    expect(errors).toEqual([]);
  }, 20_000);

  it('applies every theme, scheme and editor override', async () => {
    const { backend, engine } = await boot();
    const app = mount(IslandApp, { target: document.body, props: { backend, engine } });
    await settle();
    for (const theme of engine.themes) {
      for (const scheme of theme.schemes) {
        await backend.settings.patch({ theme: { id: theme.id, scheme } });
        await settle(10);
        expect(document.documentElement.dataset.theme).toBe(theme.id);
        expect(document.documentElement.dataset.scheme).toBe(scheme);
      }
    }
    const overrides = Object.fromEntries(CONTROLS.filter((d) => d.kind === 'range').map((d) => [d.key, d.max === 22 ? PILL : d.max]));
    await backend.settings.patch({ theme: { overrides: { paper: { ...overrides, liquid: true, iconStyle: 'Sharp', fontUi: 'JetBrains Mono', colors: { light: { accent: '#123456' } } } } } });
    await settle();
    expect(document.getElementById('rice-overrides')?.textContent).toContain('--accent: #123456');
    engine.setTimeScale(0.2);
    engine.reducedOverride = true;
    await settle();
    unmount(app);
    expect(errors).toEqual([]);
  }, 20_000);
});

describe('other windows', () => {
  it('renders every settings page and the lab and gallery', async () => {
    const { backend, engine } = await boot();
    const settings = mount(SettingsApp, { target: document.body, props: { backend, engine } });
    for (const page of ['appearance', 'island', 'panel', 'calendar', 'timers', 'language', 'about']) {
      location.hash = page;
      window.dispatchEvent(new HashChangeEvent('hashchange'));
      await settle();
      expect(document.querySelector('.settings-title')).not.toBeNull();
    }
    unmount(settings);

    const lab = mount(LabApp, { target: document.body, props: { backend, engine } });
    await settle();
    document.querySelectorAll<HTMLButtonElement>('.lab-btn').forEach((b) => b.click());
    await settle(100);
    unmount(lab);

    const gallery = mount(GalleryApp, { target: document.body, props: { backend, engine } });
    await settle();
    // One column per theme and scheme.
    const columns = BUILTIN_THEMES.reduce((n, t) => n + t.schemes.length, 0);
    expect(document.querySelectorAll('.g-col').length).toBe(columns);
    unmount(gallery);

    // Break window: shows the countdown, then the "back to work" face.
    const now = Date.now();
    await backend.transport.invoke('break_show', { endsAt: now + 300_000, remaining: 300_000, duration: 300_000, kind: 'short', round: 2, rounds: 4 });
    const breakApp = mount(BreakApp, { target: document.body, props: { backend, engine } });
    await settle(60);
    expect(document.querySelector('.break__time')?.textContent).toMatch(/\d/);
    // The current track with its controls, so music can be paused without leaving the break.
    expect(document.querySelector('.break__media-title')?.textContent).toBe(backend.media.current?.title);
    expect(document.querySelectorAll('.break__media .icon-btn').length).toBe(3);
    await backend.transport.invoke('break_show', { endsAt: now - 1, remaining: 0, duration: 300_000, kind: 'long', round: 4, rounds: 4 });
    await settle(60);
    expect(document.querySelector('.break__back')).not.toBeNull();
    unmount(breakApp);
    await backend.transport.invoke('break_hide');
    expect(errors).toEqual([]);
  }, 20_000);
});
