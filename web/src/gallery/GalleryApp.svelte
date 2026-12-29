<script lang="ts">
  import { provideBackend, type Backend } from '$backend/index';
  import { COVERS, WALLPAPERS } from '$backend/mock/art';
  import { provideEngine, type ThemeEngine } from '$design/engine.svelte';
  import { fmt, i18n } from '$i18n/i18n.svelte';
  import AppIcon from '$ui/AppIcon.svelte';
  import Art from '$ui/Art.svelte';
  import Banner from '$ui/Banner.svelte';
  import Battery from '$ui/Battery.svelte';
  import Check from '$ui/Check.svelte';
  import ColorInput from '$ui/ColorInput.svelte';
  import Empty from '$ui/Empty.svelte';
  import Equalizer from '$ui/Equalizer.svelte';
  import Icon from '$ui/Icon.svelte';
  import Progress from '$ui/Progress.svelte';
  import Range from '$ui/Range.svelte';
  import Segmented from '$ui/Segmented.svelte';
  import Slider from '$ui/Slider.svelte';
  import SmallTile from '$ui/SmallTile.svelte';
  import Spark from '$ui/Spark.svelte';
  import Stepper from '$ui/Stepper.svelte';
  import Switch from '$ui/Switch.svelte';
  import Tabs from '$ui/Tabs.svelte';
  import Tile from '$ui/Tile.svelte';
  import Mascot from '$island/mascot/Mascot.svelte';
  import FileSearchCard from '$settings/FileSearchCard.svelte';
  import SmartSearchCard from '$settings/SmartSearchCard.svelte';
  import type { SmartFolder } from '$backend/contract';

  interface Props {
    backend: Backend;
    engine: ThemeEngine;
  }

  const props: Props = $props();
  // svelte-ignore state_referenced_locally
  provideBackend(props.backend);
  // svelte-ignore state_referenced_locally
  provideEngine(props.engine);
  // svelte-ignore state_referenced_locally
  const engine = props.engine;

  const g = $derived(i18n.m.gallery);
  const m = $derived(i18n.m);
  const columns = $derived(engine.themes.flatMap((t) => t.schemes.map((scheme) => ({ theme: t, scheme }))));
  /** Shared folders in every state the smart search card shows (data, not UI text). */
  const SMART_FOLDERS: SmartFolder[] = [
    { index: 'a', path: 'C:\\Users\\me\\Documents\\Tresor', content: ['notes'], state: 'ready', notes: 1834, photos: null },
    { index: 'b', path: 'C:\\Users\\me\\Pictures', content: ['photos'], state: 'syncing', notes: null, photos: 4211 },
    { index: 'c', path: 'D:\\Archiv\\Reisen 2019 bis 2024 mit einem sehr langen Ordnernamen', content: ['notes', 'photos'], state: 'pending', notes: 1, photos: 1530 },
  ];
  const smartNoop = { ontoggle: () => {}, onretry: () => {}, onshare: () => {}, onconfirm: () => {}, onremove: () => {}, onrepo: () => {} };
  const samples = Array.from({ length: 32 }, (_, i) => 30 + Math.sin(i / 3) * 18 + Math.cos(i / 1.7) * 9);
</script>

<header class="g-head">
  <div>
    <h1>{g.title}</h1>
    <p>{g.intro}</p>
  </div>
  <a href="lab.html">← {g.backToLab}</a>
</header>

<main class="g-matrix">
  {#each columns as { theme, scheme } (`${theme.id}-${scheme}`)}
    <section class="g-col theme-scope" data-theme={theme.id} data-scheme={scheme} aria-label="{theme.name} {scheme}">
      <header>
        <h2>{theme.name}</h2>
        <p>{scheme === 'dark' ? g.dark : g.light}</p>
      </header>

      <div class="g-section">
        <h3>{g.islandCompact}</h3>
        <div class="g-inline">
          <div class="g-island"><div class="view view--clock" data-compact><span class="island-clock num">14:32<span class="island-clock__sec">:07</span></span><span class="island-unread"></span></div></div>
          <div class="g-island"><div class="view view--timer" data-compact><Icon name="hourglass_top" /><span class="timer-time num">4:59</span></div></div>
          <div class="g-island">
            <div class="view view--pomodoro" data-compact>
              <span class="pomo-island"><Icon name="target" /><span class="pomo-island__phase">{m.pomodoro.phases.focus}</span><span class="timer-time num">18:42</span></span>
            </div>
          </div>
          <div class="g-island">
            <div class="view view--pomodoro" data-compact>
              <span class="pomo-island is-break"><Icon name="coffee" /><span class="pomo-island__phase">{m.pomodoro.phases.short}</span><span class="timer-time num">3:10</span></span>
            </div>
          </div>
          <div class="g-island">
            <div class="view view--music" data-compact>
              <Art src={COVERS.nachtfahrt ?? null} class="art--island" />
              <span class="island-track"><span class="island-track__title">Nachtfahrt</span><span class="island-track__artist">Kollektiv Ost</span></span>
              <Equalizer playing />
            </div>
          </div>
          <div class="g-island">
            <div class="view view--agentStatus" data-compact>
              <Mascot still class="mascot--compact" />
              <span class="agent-status"><span>{m.agents.done(m.agents.names.claude)}</span><span class="agent-status__project">rice</span></span>
            </div>
          </div>
        </div>
      </div>

      <div class="g-section">
        <h3>{g.islandLive}</h3>
        <div class="g-stack">
          <div class="g-island g-island--live">
            <div class="view view--notification">
              <div class="nv">
                <AppIcon name="Signal" />
                <div class="truncate">
                  <div class="nv-meta"><span>Signal</span><span>{m.common.justNow}</span></div>
                  <div class="nv-title truncate">Lea Hoffmann</div>
                  <div class="nv-body truncate">Bist du heute Abend dabei?</div>
                </div>
              </div>
            </div>
          </div>
          <div class="g-island g-island--live">
            <div class="view view--heldNotifications">
              <div class="nv">
                <AppIcon name="Teams" />
                <div class="truncate">
                  <div class="nv-meta"><span class="truncate">{m.island.heldMeta}</span></div>
                  <div class="nv-title truncate">{m.island.held(5)}</div>
                  <div class="nv-body truncate">{fmt.list(['Teams', 'Signal', 'Outlook'])}</div>
                </div>
              </div>
            </div>
          </div>
          <div class="g-island g-island--live g-island--fill">
            <div class="view view--launcher">
              <div class="launcher">
                <label class="launcher__field">
                  <Icon name="search" />
                  <input value="co" readonly aria-label={m.launcher.label} placeholder={m.launcher.placeholder(true, false)} />
                </label>
                <ul class="launcher__list" role="listbox" aria-label={m.launcher.results}>
                  <li class="launcher__row is-selected" role="option" aria-selected="true">
                    <AppIcon name="Visual Studio Code" />
                    <span class="launcher__name truncate">Visual Studio Code</span>
                    <span class="launcher__hint">{m.launcher.open}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                  <li class="launcher__row" role="option" aria-selected="false">
                    <AppIcon name="Copilot" />
                    <span class="launcher__name truncate">Copilot</span>
                    <span class="launcher__hint">{m.launcher.open}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                  <li class="launcher__row" role="option" aria-selected="false">
                    <span class="launcher__glyph"><Icon name="dashboard" /></span>
                    <span class="launcher__name truncate">{m.launcher.commands.controlCenter}</span>
                    <span class="launcher__hint">{m.launcher.run}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                </ul>
              </div>
            </div>
          </div>
          <div class="g-island g-island--live g-island--fill">
            <div class="view view--launcher">
              <div class="launcher">
                <label class="launcher__field">
                  <Icon name="search" />
                  <input value="" readonly aria-label={m.launcher.label} placeholder={m.launcher.placeholder(false, false)} />
                </label>
                <p class="launcher__note is-error">{m.launcher.failed('Paint')}</p>
                <p class="launcher__note">{m.launcher.noResults}</p>
              </div>
            </div>
          </div>
          {#each [null, 'allow'] as decided (decided)}
            <div class="g-island g-island--live">
              <div class="view view--live view--agent">
                <div class="agent-head">
                  <Mascot still class="mascot--live" />
                  <div class="agent-text">
                    <div class="nv-meta"><span class="truncate">{m.agents.names.claude} · rice</span><span>{m.agents.more(1)}</span></div>
                    <div class="agent-title">{decided === null ? 'Frontend und Rust-Code prüfen, danach alle Tests im Workspace ausführen' : m.agents.asks.command}</div>
                  </div>
                </div>
                <div class="agent-detail">pnpm verify &amp;&amp; cargo clippy --workspace --all-targets -- -D warnings &amp;&amp; cargo test --workspace</div>
                <div class="live-actions agent-actions" class:is-decided={decided !== null}>
                  <button class="btn btn--tonal has-state" disabled={decided !== null}><Icon name="terminal" />{m.agents.terminal}</button>
                  <button class="btn btn--tonal has-state" disabled={decided !== null}><Icon name="block" />{m.agents.deny}</button>
                  <button class="btn btn--filled has-state" class:is-chosen={decided !== null} disabled={decided !== null}><Icon name="check" />{m.agents.allow}</button>
                </div>
              </div>
            </div>
          {/each}
          <div class="g-island"><div class="view view--osd"><span class="osd-icon"><Icon name="volume_down" /></span><div class="osd-bar"><div class="osd__fill" style:--v={0.48}></div></div><span class="osd-value num">48</span></div></div>
          <div class="g-island g-island--live">
            <div class="view view--live view--timer-expanded">
              <div class="qa-head">
                <span class="qa-ring" style:--p={0.62}><Icon name="hourglass_top" class="ic--sm" /></span>
                <span class="stack"><span class="live-sub truncate">{m.timers.defaultName} · {m.timers.moreTimers(1)}</span><span class="qa-time num">3:06</span></span>
              </div>
              <div class="qa-actions">
                <button class="qa-btn has-state"><Icon name="more_time" />{m.timers.addMinute}</button>
                <button class="qa-btn has-state is-hover"><Icon name="pause" />{m.timers.pause}</button>
                <button class="qa-btn has-state"><Icon name="close" />{m.timers.cancel}</button>
              </div>
            </div>
          </div>
          <div class="g-island g-island--live">
            <div class="view view--live view--pomodoro-expanded">
              <div class="qa-head">
                <span class="qa-ring is-break" style:--p={0.35}><Icon name="coffee" class="ic--sm" /></span>
                <span class="stack"><span class="live-sub truncate">{m.pomodoro.phases.short}</span><span class="qa-time num">1:45</span></span>
              </div>
              <span class="pomo-dots"><i class="is-done"></i><i class="is-done"></i><i></i><i></i></span>
              <div class="qa-actions">
                <button class="qa-btn has-state"><Icon name="pause" />{m.pomodoro.pause}</button>
                <button class="qa-btn has-state"><Icon name="skip_next" />{m.pomodoro.skip}</button>
                <button class="qa-btn has-state" disabled><Icon name="stop" />{m.pomodoro.stop}</button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div class="g-section">
        <h3>{g.tileStates}</h3>
        <div class="g-grid">
          <Tile id="wifi" label={m.tiles.wifi} sub="FRITZ!Box 7590" icon="wifi" on={false} detail />
          <Tile id="wifi" label={m.tiles.wifi} sub="FRITZ!Box 7590" icon="wifi" on detail />
          <Tile id="dnd" label={m.tiles.dnd} sub={m.common.off} icon="do_not_disturb_on" on={false} state="hover" />
          <Tile id="night" label={m.tiles.night} sub={m.tiles.nightOn} icon="nightlight" on state="pressed" />
          <Tile id="bluetooth" label={m.tiles.bluetooth} sub={m.tiles.devicesConnected(2)} icon="bluetooth" on={false} detail state="focus" />
          <Tile id="hotspot" label={m.tiles.hotspot} sub={m.tiles.unsupported} icon="wifi_tethering" on={false} unavailable />
        </div>
        <div class="g-grid g-grid--4" style:margin-top="var(--space-2)">
          <SmallTile id="airplane" label={m.tiles.airplane} icon="airplanemode_active" on={false} />
          <SmallTile id="saver" label={m.tiles.saver} icon="energy_savings_leaf" on />
          <SmallTile id="mic" label={m.tiles.mic} icon="mic" on state="hover" />
          <SmallTile id="hotspot" label={m.tiles.hotspot} icon="wifi_tethering" on={false} unavailable />
        </div>
      </div>

      <div class="g-section">
        <h3>{g.controls}</h3>
        <div class="g-stack">
          <Slider value={0.32} icon="volume_down" label={m.sliders.volume} onchange={() => {}} />
          <Slider value={0.82} icon="brightness_high" label={m.sliders.brightness} onchange={() => {}} />
          <div class="g-inline">
            <Switch checked={false} label={m.common.off} />
            <Switch checked label={m.common.on} />
            <Switch checked focus label={m.common.on} />
            <Switch checked={false} disabled label={m.common.notAvailable} />
          </div>
          <Range value={0.6} min={0} max={1} step={0.05} label={m.settings.editor.textScale} oninput={() => {}} />
          <div class="g-inline">
            <Stepper value={25} min={5} max={120} step={5} label={m.pomodoro.focusMinutes} text={m.timers.minutesShort(25)} onchange={() => {}} />
            <Stepper value={2} min={2} max={8} label={m.pomodoro.sessionsUntilLongBreak} text={m.pomodoro.sessions(2)} onchange={() => {}} />
          </div>
        </div>
      </div>

      <div class="g-section">
        <h3>{g.buttons}</h3>
        <div class="g-stack">
          <div class="g-inline">
            <button class="btn btn--filled has-state">{m.wifi.connect}</button>
            <button class="btn btn--tonal has-state">{m.timers.pause}</button>
            <button class="btn btn--text has-state">{m.notifications.clearAll}</button>
            <button class="btn btn--filled has-state" disabled>{m.timers.start}</button>
          </div>
          <div class="g-inline">
            <button class="icon-btn has-state" aria-label={m.header.settings}><Icon name="settings" /></button>
            <button class="icon-btn has-state is-hover" aria-label={m.header.editTiles}><Icon name="edit" /></button>
            <button class="icon-btn has-state is-focus" aria-label={m.header.power}><Icon name="power_settings_new" /></button>
            <button class="icon-btn has-state p-power has-update" aria-label={m.header.powerUpdate}><Icon name="power_settings_new" /></button>
            <span class="chip">{m.tasks.all}</span>
            <span class="chip is-selected">Rice</span>
            <span class="chip chip--accent">{m.format.until(25)}</span>
          </div>
          <Segmented
            label={m.sections.timers}
            value="timer"
            options={[
              { value: 'timer', label: m.timers.modes.timer },
              { value: 'stopwatch', label: m.timers.modes.stopwatch },
              { value: 'alarm', label: m.timers.modes.alarm },
              { value: 'pomodoro', label: m.timers.modes.pomodoro },
            ]}
            onchange={() => {}}
          />
        </div>
      </div>

      <div class="g-section">
        <h3>{g.tabs}</h3>
        <Tabs
          label={m.sections.label}
          active="calendar"
          onselect={() => {}}
          items={[
            { id: 'notifications', label: m.sections.notifications, icon: 'notifications', badge: 3 },
            { id: 'calendar', label: m.sections.calendar, icon: 'calendar_month' },
            { id: 'tasks', label: m.sections.tasks, icon: 'task_alt' },
            { id: 'timers', label: m.sections.timers, icon: 'timer' },
            { id: 'system', label: m.sections.system, icon: 'monitoring' },
          ]}
        />
      </div>

      <div class="g-section g-card">
        <div class="section-label">{m.wifi.connected}</div>
        <div class="net is-connected"><div class="row"><Icon name="signal_wifi_4_bar" /><span class="stack"><span class="row__title">FRITZ!Box 7590 KL</span><span class="row__sub">{m.wifi.connectedDetail('5 GHz · WPA3')}</span></span><span class="row__trail"><Icon name="lock" class="ic--sm" /></span></div></div>
        <div class="section-label">{m.wifi.available} <Icon name="progress_activity" class="spin" /></div>
        <div class="net"><div class="row has-state is-hover"><Icon name="network_wifi_2_bar" /><span class="stack"><span class="row__title">o2-WLAN61</span><span class="row__sub is-error">{m.wifi.wrongKey}</span></span><span class="row__trail"><Icon name="lock" class="ic--sm" /></span></div></div>
        <div class="net is-connected"><div class="row"><Icon name="headphones" /><span class="stack"><span class="row__title">WH-1000XM5</span><span class="row__sub">{m.bluetooth.statusConnected(m.bluetooth.kinds.headphones)}</span></span><span class="row__trail"><span class="device__battery num"><Battery level={0.78} />78</span></span></div></div>
      </div>

      <div class="g-section">
        <h3>{g.pomodoro}</h3>
        <div class="g-inline g-inline--center">
          <div class="pomo-dial" style:--p={0.64}>
            <span class="pomo-dial__phase"><Icon name="target" class="ic--sm" />{m.pomodoro.phases.focus}</span>
            <span class="pomo-dial__time num">16:02</span>
            <span class="pomo-dots"><i class="is-done"></i><i class="is-current"></i><i></i><i></i></span>
          </div>
        </div>
      </div>

      <div class="g-section">
        <h3>{g.notification}</h3>
        <article class="notif">
          <AppIcon name="Discord" />
          <div class="notif__main">
            <div class="notif__meta"><span>Discord</span><span>{m.format.ago(14)}</span></div>
            <div class="notif__title">#rice-dev · Tom</div>
            <div class="notif__body">Hast du die neue Island schon getestet? Das Aufklappen ist absurd smooth.</div>
          </div>
        </article>
      </div>

      <div class="g-section">
        <h3>{g.calendarTasks}</h3>
        <div class="g-stack">
          <div class="event-row is-past" style:--c="#5b8def"><span class="event-row__bar"></span><span class="event-row__time num"><span>09:30</span><span>09:45</span></span><span class="stack"><span class="event-row__title">Daily Stand-up</span><span class="event-row__meta">Arbeit · Teams</span></span></div>
          <div class="now-line num">14:32</div>
          <div class="event-row" style:--c="#3fb68b"><span class="event-row__bar"></span><span class="event-row__time num"><span>15:00</span><span>15:45</span></span><span class="stack"><span class="event-row__title">Pairing: Tauri-Fenster-Spike</span><span class="event-row__meta">Rice · Discord</span></span><span class="chip chip--accent">{m.format.until(28)}</span></div>
          <ul>
            <li class="task"><Check checked={false} label="Island-Konzept auswählen" /><div class="task__main"><div class="task__title">Island-Konzept auswählen</div><div class="task__meta"><span class="dot" style:--c="#3fb68b"></span>Rice · <span class="due is-today">{m.tasks.due.today}</span></div></div></li>
            <li class="task"><Check checked={false} label="Steuererklärung" /><div class="task__main"><div class="task__title">Steuererklärung abgeben</div><div class="task__meta"><span class="dot" style:--c="#e5774f"></span>Privat · <span class="due is-overdue">{m.tasks.due.overdue}</span></div></div></li>
            <li class="task is-done"><Check checked label="Wallpaper aussuchen" /><div class="task__main"><div class="task__title">Wallpaper aussuchen</div><div class="task__meta"><span class="dot" style:--c="#3fb68b"></span>Rice</div></div></li>
          </ul>
        </div>
      </div>

      <div class="g-section">
        <h3>{g.system}</h3>
        <div class="meters" style:padding="0">
          <div class="meter"><div class="meter__head"><span class="meter__label">{m.system.cpu}</span><span class="meter__value num">34<small>%</small></span></div><Spark values={samples} max={100} /><div class="meter__sub">AMD Ryzen 7 7800X3D · {fmt.num(4.7)} GHz</div></div>
          <div class="meter"><div class="meter__head"><span class="meter__label">{m.system.ram}</span><span class="meter__value num">{fmt.num(11.4)}<small>GB</small></span></div><div class="meter__bar"><div class="meter__fill" style:--p={0.36}></div></div><div class="meter__sub">{m.system.ofTotal(fmt.bytes(32 * 1024 ** 3), 36)}</div></div>
        </div>
      </div>

      <div class="g-section">
        <h3>{g.media}</h3>
        <section class="media" style:min-height="132px">
          <Art src={COVERS.glasshouse ?? null} class="media__backdrop" />
          <div class="media__row">
            <Art src={COVERS.glasshouse ?? null} class="media__art" />
            <div class="truncate"><div class="media__title truncate">Glasshouse</div><div class="media__artist truncate">Mara Lind</div></div>
            <div class="media__controls">
              <button class="icon-btn has-state" aria-label={m.media.previous}><Icon name="skip_previous" /></button>
              <button class="icon-btn has-state media__play" aria-label={m.media.playPause}><Icon name="pause" /></button>
              <button class="icon-btn has-state" aria-label={m.media.next}><Icon name="skip_next" /></button>
            </div>
          </div>
          <Progress position={84} duration={252} label={m.media.seek} />
        </section>
      </div>

      <div class="g-section">
        <h3>{g.quickSearch}</h3>
        <div class="g-stack">
          <div class="g-island g-island--live g-island--fill">
            <div class="view view--launcher">
              <div class="launcher">
                <label class="launcher__field">
                  <Icon name="search" />
                  <input value="rechnung" readonly aria-label={m.launcher.label} placeholder={m.launcher.placeholder(true, false)} />
                </label>
                <ul class="launcher__list" role="listbox" aria-label={m.launcher.results}>
                  <li class="launcher__row" role="option" aria-selected="false">
                    <AppIcon name="Rechner" />
                    <span class="launcher__name truncate">Rechner</span>
                    <span class="launcher__hint">{m.launcher.open}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                  <li class="launcher__group" role="presentation">{m.launcher.files}</li>
                  <li class="launcher__row is-selected" role="option" aria-selected="true">
                    <span class="launcher__glyph"><Icon name="draft" /></span>
                    <span class="launcher__text">
                      <span class="launcher__name truncate">Rechnung Handwerker.pdf</span>
                      <span class="launcher__sub truncate">Dokumente › Steuer · {fmt.shortDate(new Date(2026, 11, 18))}</span>
                    </span>
                    <span class="launcher__hint">{m.launcher.open}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                  <li class="launcher__row" role="option" aria-selected="false">
                    <span class="launcher__glyph"><Icon name="folder" /></span>
                    <span class="launcher__text">
                      <span class="launcher__name truncate">Rechnungen</span>
                      <span class="launcher__sub truncate">Dokumente · {fmt.shortDate(new Date(2026, 10, 2))}</span>
                    </span>
                    <span class="launcher__hint">{m.launcher.open}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                  <li class="launcher__row" role="option" aria-selected="false">
                    <span class="launcher__glyph"><Icon name="draft" /></span>
                    <span class="launcher__text">
                      <span class="launcher__name truncate">Rechnung Strom 2026 mit einem sehr langen Dateinamen.xlsx</span>
                      <span class="launcher__sub truncate">D: › Archiv › Haushalt › Energie › Abrechnungen · {fmt.shortDate(new Date(2026, 0, 9))}</span>
                    </span>
                    <span class="launcher__hint">{m.launcher.open}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                </ul>
              </div>
            </div>
          </div>
          <div class="g-island g-island--live g-island--fill">
            <div class="view view--launcher">
              <div class="launcher">
                <label class="launcher__field">
                  <Icon name="search" />
                  <input value="berge im sommer" readonly aria-label={m.launcher.label} placeholder={m.launcher.placeholder(true, true)} />
                </label>
                <ul class="launcher__list" role="listbox" aria-label={m.launcher.results}>
                  <li class="launcher__row" role="option" aria-selected="false">
                    <span class="launcher__glyph"><Icon name="timer" /></span>
                    <span class="launcher__name truncate">{m.launcher.commands.pomodoroStart}</span>
                    <span class="launcher__hint">{m.launcher.run}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                  <li class="launcher__group" role="presentation">{m.launcher.notes}</li>
                  <li class="launcher__row is-selected" role="option" aria-selected="true">
                    <span class="launcher__glyph"><Icon name="description" /></span>
                    <span class="launcher__text">
                      <span class="launcher__name truncate">Norwegen 2027</span>
                      <span class="launcher__sub truncate">Reisen › Route › Lofoten · Fähre ab Bodø am Morgen nehmen, dann über Reine nach Å</span>
                    </span>
                    <span class="launcher__hint">{m.launcher.open}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                  <li class="launcher__row" role="option" aria-selected="false">
                    <span class="launcher__glyph"><Icon name="description" /></span>
                    <span class="launcher__name truncate">Wanderungen</span>
                    <span class="launcher__hint">{m.launcher.open}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                  <li class="launcher__group" role="presentation">{m.launcher.photos}</li>
                  <li class="launcher__photos" role="presentation">
                    <div class="launcher__photo is-selected" role="option" aria-selected="true" aria-label={m.launcher.photo('IMG_2041.jpg', fmt.shortDate(new Date(2026, 7, 12)))}>
                      <img class="launcher__thumb" src={WALLPAPERS[0]?.url} alt="" />
                      <span class="launcher__caption truncate">{fmt.shortDate(new Date(2026, 7, 12))}</span>
                    </div>
                    <div class="launcher__photo" role="option" aria-selected="false" aria-label={m.launcher.photo('IMG_2107.jpg', null)}>
                      <img class="launcher__thumb" src={WALLPAPERS[2]?.url} alt="" />
                      <span class="launcher__caption truncate">IMG_2107.jpg</span>
                    </div>
                    <div class="launcher__photo" role="option" aria-selected="false" aria-label={m.launcher.photo('Kater.png', null)}>
                      <span class="launcher__thumb launcher__thumb--empty"><Icon name="image" /></span>
                      <span class="launcher__caption truncate">Kater.png</span>
                    </div>
                  </li>
                </ul>
              </div>
            </div>
          </div>
          <div class="g-island g-island--live g-island--fill">
            <div class="view view--launcher">
              <div class="launcher">
                <label class="launcher__field">
                  <Icon name="search" />
                  <input value="rezept" readonly aria-label={m.launcher.label} placeholder={m.launcher.placeholder(false, true)} />
                </label>
                <p class="launcher__note is-error">{m.launcher.failedOpen('Sauerteigbrot')}</p>
                <ul class="launcher__list" role="listbox" aria-label={m.launcher.results} aria-busy="true">
                  <li class="launcher__group" role="presentation"><Icon name="progress_activity" class="spin ic--sm" />{m.launcher.warming}</li>
                  <li class="launcher__row launcher__row--info is-selected" role="option" aria-selected="true">
                    <span class="launcher__glyph"><Icon name="cloud_off" /></span>
                    <span class="launcher__name truncate">{m.launcher.unavailable}</span>
                    <span class="launcher__hint">{m.launcher.unavailableAction}<Icon name="keyboard_return" class="ic--sm" /></span>
                  </li>
                </ul>
              </div>
            </div>
          </div>
          <FileSearchCard enabled ontoggle={() => {}} />
          <FileSearchCard enabled={false} ontoggle={() => {}} />
          <SmartSearchCard enabled={false} status={null} sharing={null} message={null} confirming={null} {...smartNoop} />
          <SmartSearchCard enabled status={null} sharing={null} message={null} confirming={null} {...smartNoop} />
          <SmartSearchCard enabled status={{ state: 'not_installed', folders: [], problem: null }} sharing={null} message={null} confirming={null} {...smartNoop} />
          <SmartSearchCard enabled status={{ state: 'unreachable', folders: [], problem: null }} sharing={null} message={null} confirming={null} {...smartNoop} />
          <SmartSearchCard enabled status={{ state: 'ready', folders: [], problem: null }} sharing={null} message={{ text: m.settings.launcher.errors.declined, tone: 'info' }} confirming={null} {...smartNoop} />
          <SmartSearchCard
            enabled
            status={{ state: 'ready', folders: SMART_FOLDERS, problem: 'Die Modelle für die Suche fehlen noch.' }}
            sharing="photos"
            message={{ text: m.settings.launcher.errors.invalid, tone: 'error' }}
            confirming="c:photos"
            {...smartNoop}
          />
        </div>
      </div>

      <div class="g-section">
        <h3>{g.fields}</h3>
        <div class="g-stack">
          <label class="field"><Icon name="add" /><input placeholder={m.tasks.newIn('Rice')} aria-label={m.tasks.newLabel} /></label>
          <div class="setting">
            <div><div class="setting__label">{m.settings.shortcuts.launcher}</div></div>
            <div class="setting__control">
              <label class="field is-disabled"><input value="Alt+Space" disabled aria-label={m.settings.shortcuts.keys(m.settings.shortcuts.launcher)} /></label>
              <Switch checked={false} label={m.settings.shortcuts.on(m.settings.shortcuts.launcher)} onchange={() => {}} />
            </div>
          </div>
          <Banner tone="warning" icon="warning" title={m.settings.shortcuts.conflict} />
          <Banner tone="warning" icon="keyboard" title={m.settings.shortcuts.taken('Alt+Space', m.settings.shortcuts.launcher)} body={m.settings.shortcuts.takenBody}>
            <button class="btn btn--tonal has-state"><Icon name="sync" />{m.settings.shortcuts.retry}</button>
          </Banner>
          <Banner tone="error" icon="keyboard" title={m.settings.shortcuts.invalid('Strg+Ä+K', m.settings.shortcuts.controlCenter)} body={m.settings.shortcuts.invalidBody} />
          <ColorInput value="#0a84ff" label={m.settings.editor.accent} oninput={() => {}} />
          <Banner tone="warning" icon="location_on" title={m.wifi.permissionTitle} body={m.wifi.permissionHint}>
            <button class="btn btn--tonal has-state">{m.wifi.permissionAction}</button>
          </Banner>
        </div>
      </div>

      <div class="g-section">
        <h3>{g.clipboard}</h3>
        <div class="g-stack">
          <div class="g-island g-island--live">
            <div class="view view--screenshot">
              <div class="shot-view">
                <img class="shot-view__img" src={WALLPAPERS[1]?.url} alt="" draggable="false" />
                <div class="truncate">
                  <div class="nv-title truncate">{m.island.screenshot}</div>
                  <div class="nv-body truncate">{m.island.screenshotHint}</div>
                </div>
              </div>
            </div>
          </div>
          <ul class="clip-list">
            <li class="clip">
              <button class="clip__main has-state">
                <span class="clip__icon"><Icon name="content_paste" /></span>
                <span class="clip__body"><span class="clip__text">Treffen wir uns um 15 Uhr im Café am Markt?{'\n'}Ich bringe die Entwürfe für die Island mit – und den Akku für die Kamera, den Ständer und das Licht.</span><span class="clip__meta">{m.format.ago(14)}</span></span>
              </button>
              <button class="icon-btn has-state clip__remove" aria-label={m.clipboard.remove}><Icon name="close" /></button>
            </li>
            <li class="clip is-hover">
              <button class="clip__main has-state is-draggable is-hover">
                <span class="clip-thumb"><img class="clip-thumb__img" src={COVERS.glasshouse} alt="" draggable="false" /></span>
                <span class="clip__body"><span class="clip__text">{m.clipboard.imageSize(fmt.pixels(1280, 800))}</span><span class="clip__meta is-copied">{m.clipboard.copied}</span></span>
              </button>
              <button class="icon-btn has-state clip__remove" aria-label={m.clipboard.remove}><Icon name="close" /></button>
            </li>
            <li class="clip">
              <button class="clip__main has-state is-draggable">
                <span class="clip-thumb"><span class="clip-thumb__img is-loading"></span></span>
                <span class="clip__body"><span class="clip__text">{m.clipboard.imageSize(fmt.pixels(3840, 2160))}</span><span class="clip__meta is-error">{m.clipboard.failed}</span></span>
              </button>
            </li>
            <li class="clip">
              <button class="clip__main has-state">
                <span class="clip__icon"><Icon name="description" /></span>
                <span class="clip__body"><span class="clip__text">{fmt.list(['Urlaub-01.jpg', 'Urlaub-02.jpg', 'Urlaub-03.jpg'])}</span><span class="clip__meta">{m.clipboard.files(3)} · {m.format.ago(75)}</span></span>
              </button>
            </li>
          </ul>
          <ul class="shot-grid">
            <li class="shot is-hover">
              <button class="shot__main has-state is-draggable is-hover">
                <span class="clip-thumb clip-thumb--shot"><img class="clip-thumb__img" src={WALLPAPERS[0]?.url} alt="" draggable="false" /></span>
                <span class="shot__meta">{m.format.ago(3)}</span>
              </button>
              <button class="icon-btn has-state shot__open" aria-label={m.clipboard.shots.open}><Icon name="open_in_new" /></button>
            </li>
            <li class="shot">
              <button class="shot__main has-state is-draggable">
                <span class="clip-thumb clip-thumb--shot"><span class="clip-thumb__img is-missing"><Icon name="screenshot_monitor" /></span></span>
                <span class="shot__meta is-copied">{m.clipboard.copied}</span>
              </button>
            </li>
          </ul>
        </div>
      </div>

      <div class="g-section g-card">
        <Empty icon="done_all" title={m.notifications.emptyTitle} body={m.notifications.emptyBody} />
      </div>
      <div class="g-section g-card">
        <Empty icon="content_paste_off" title={m.clipboard.offTitle} body={m.clipboard.offBody}>
          <button class="btn btn--tonal has-state">{m.clipboard.turnOn}</button>
        </Empty>
      </div>
    </section>
  {/each}
</main>
