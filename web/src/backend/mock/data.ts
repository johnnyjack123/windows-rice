/**
 * Seed data of the simulated backend. Content (titles, names) is data, not
 * UI text, and therefore not translated.
 */
import type { AgentRequest, AgentStatus, BluetoothDevice, Calendar, CalendarEvent, ClipEntry, FileResult, LauncherApp, ProcessInfo, SmartFolder, SmartResult, Task, WifiNetwork } from '../contract';
import { appIcon, COVERS, WALLPAPERS } from './art';

/** A simulated track. */
export interface MockTrack {
  id: string;
  title: string;
  artist: string;
  album: string;
  duration: number;
  art: string;
}

/** Tracks of the simulated media session. */
export const TRACKS: MockTrack[] = [
  { id: 'nachtfahrt', title: 'Nachtfahrt', artist: 'Kollektiv Ost', album: 'Autobahn bei Nacht', duration: 221, art: COVERS.nachtfahrt },
  { id: 'glasshouse', title: 'Glasshouse', artist: 'Mara Lind', album: 'Greenhouse Effect', duration: 252, art: COVERS.glasshouse },
  { id: 'lowtide', title: 'Low Tide', artist: 'Harbour & Co.', album: 'Coastlines', duration: 185, art: COVERS.lowtide },
  { id: 'leipzig', title: 'Sommer in Leipzig', artist: 'Die Fernen', album: 'Ostwärts', duration: 238, art: COVERS.leipzig },
];

/** Notification template without id and time. */
export interface MockNotification {
  appId: string;
  appName: string;
  iconUrl: string | null;
  title: string;
  body: string;
}

const SIGNAL = appIcon('#3a76f0', 'chat');

/** Notifications present at start, with their age in minutes. */
export const INITIAL_NOTIFICATIONS: Array<MockNotification & { minutesAgo: number }> = [
  { appId: 'signal', appName: 'Signal', iconUrl: SIGNAL, title: 'Lea Hoffmann', body: 'Bist du heute Abend dabei? Wir wollten so gegen 19 Uhr los.', minutesAgo: 2 },
  { appId: 'discord', appName: 'Discord', iconUrl: appIcon('#5865f2', 'forum'), title: '#rice-dev · Tom', body: 'Hast du die neue Island schon getestet? Das Aufklappen ist absurd smooth.', minutesAgo: 14 },
  { appId: 'thunderbird', appName: 'Thunderbird', iconUrl: appIcon('#1373d9', 'mail'), title: 'Paketankündigung', body: 'Dein Paket kommt morgen zwischen 10:00 und 13:00 Uhr.', minutesAgo: 38 },
];

/** Notifications the lab can deliver, in order. */
export const NOTIFICATION_POOL: MockNotification[] = [
  { appId: 'calendar', appName: 'Kalender', iconUrl: appIcon('#3fb68b', 'calendar'), title: 'Design-Review in 10 Minuten', body: 'Island-Konzepte · Jitsi' },
  { appId: 'steam', appName: 'Steam', iconUrl: appIcon('#1b2838', 'game'), title: 'Download abgeschlossen', body: 'Hades II ist bereit zum Spielen.' },
  { appId: 'signal', appName: 'Signal', iconUrl: SIGNAL, title: 'Mama', body: 'Denkst du an Sonntag? Oma freut sich schon riesig auf euch!' },
  { appId: 'windows-update', appName: 'Windows Update', iconUrl: appIcon('#0078d4', 'update'), title: 'Neustart erforderlich', body: 'Updates werden beim nächsten Neustart installiert.' },
  { appId: 'github', appName: 'GitHub', iconUrl: null, title: 'rice/shell · CI', body: 'Build #128 erfolgreich · alle Checks bestanden' },
];

/** Permission requests the lab can deliver, in order (without id and time). */
export const AGENT_REQUESTS: Array<Omit<AgentRequest, 'id' | 'time'>> = [
  {
    agent: 'claude', project: 'rice', tool: 'Bash', kind: 'command', summary: 'Frontend und Rust-Code prüfen',
    detail: 'pnpm verify && cargo clippy --workspace -- -D warnings',
  },
  { agent: 'claude', project: 'rice', tool: 'Edit', kind: 'edit', summary: null, detail: 'C:\\Users\\demo\\Projekte\\rice\\web\\src\\island\\island.css' },
  {
    agent: 'claude', project: 'nextcloud-sync', tool: 'Bash', kind: 'command', summary: 'Alle Abhängigkeiten auf die neueste Version bringen und den Lockfile neu schreiben',
    detail: 'pnpm up --latest && pnpm install --frozen-lockfile=false',
  },
  { agent: 'claude', project: 'nextcloud-sync', tool: 'WebFetch', kind: 'fetch', summary: null, detail: 'https://docs.nextcloud.com/server/latest/developer_manual/' },
  { agent: 'claude', project: 'rice', tool: 'mcp__github__create_pull_request', kind: 'mcp', summary: null, detail: 'github · create_pull_request' },
];

/** Status reports the lab can deliver, in order (without time). */
export const AGENT_STATUS: Array<Omit<AgentStatus, 'time'>> = [
  { agent: 'claude', project: 'rice', state: 'done', message: 'Der Equalizer hat jetzt ein eigenes Tempo; alle Checks sind grün.' },
  { agent: 'claude', project: 'nextcloud-sync', state: 'waiting', message: null },
];

/** Wi-Fi networks in range. */
export const NETWORKS: WifiNetwork[] = [
  { ssid: 'FRITZ!Box 7590 KL', signal: 4, secure: true, known: true, detail: '5 GHz · WPA3' },
  { ssid: 'Vodafone-3A2C', signal: 3, secure: true, known: false, detail: '' },
  { ssid: 'o2-WLAN61', signal: 2, secure: true, known: false, detail: '' },
  { ssid: 'Telekom_FON', signal: 2, secure: false, known: false, detail: '' },
  { ssid: 'DIRECT-7F-HP OfficeJet', signal: 1, secure: true, known: false, detail: '' },
  { ssid: 'Nachbarn 5G', signal: 1, secure: true, known: false, detail: '' },
];

/** Paired Bluetooth devices. */
export const DEVICES: BluetoothDevice[] = [
  { id: 'xm5', name: 'WH-1000XM5', kind: 'headphones', connected: true, battery: 0.78, canConnect: true },
  { id: 'mx', name: 'MX Master 3S', kind: 'mouse', connected: true, battery: 0.55, canConnect: true },
  { id: 'buds', name: 'Pixel Buds Pro', kind: 'earbuds', connected: false, battery: null, canConnect: true },
  { id: 'k3', name: 'Keychron K3', kind: 'keyboard', connected: false, battery: null, canConnect: true },
  { id: 'jbl', name: 'JBL Flip 6', kind: 'speaker', connected: false, battery: null, canConnect: false },
];

/** Calendars of the demo Nextcloud account. */
export const CALENDARS: Calendar[] = [
  { id: 'work', accountId: 'demo', name: 'Arbeit', color: '#5b8def', supportsEvents: true, supportsTasks: false, enabled: true },
  { id: 'private', accountId: 'demo', name: 'Privat', color: '#e5774f', supportsEvents: true, supportsTasks: true, enabled: true },
  { id: 'rice', accountId: 'demo', name: 'Rice', color: '#3fb68b', supportsEvents: true, supportsTasks: true, enabled: true },
  { id: 'shopping', accountId: 'demo', name: 'Einkauf', color: '#c9a227', supportsEvents: false, supportsTasks: true, enabled: true },
];

/**
 * Midnight of a day relative to another.
 *
 * @param base - Reference date.
 * @param offset - Days to add.
 * @returns Local midnight of that day.
 */
export function dayStart(base: Date, offset = 0): Date {
  const d = new Date(base);
  d.setHours(0, 0, 0, 0);
  d.setDate(d.getDate() + offset);
  return d;
}

/**
 * Formats a local date as "YYYY-MM-DD".
 *
 * @param d - Date.
 * @returns Date string.
 */
export function isoDay(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

/**
 * Builds the events of one day. Today's events sit around the current time
 * so the agenda always looks alive ("in 30 Min").
 *
 * @param day - Any time on the requested day.
 * @returns Events of that day.
 */
export function eventsOfDay(day: Date): CalendarEvent[] {
  const now = new Date();
  const today = dayStart(now);
  const start = dayStart(day);
  const offset = Math.round((start.getTime() - today.getTime()) / 86400000);
  const make = (id: string, calendarId: string, title: string, location: string, startMinute: number, length: number): CalendarEvent => {
    const s = new Date(start.getTime() + startMinute * 60000);
    return { id: `${id}@${isoDay(start)}`, calendarId, title, location, allDay: false, start: s.toISOString(), end: new Date(s.getTime() + length * 60000).toISOString() };
  };
  if (offset === 0) {
    const base = Math.floor((now.getHours() * 60 + now.getMinutes()) / 15) * 15;
    return [
      make('standup', 'work', 'Daily Stand-up', 'Teams', base - 285, 15),
      make('review', 'rice', 'Design-Review: Island-Konzepte', 'Jitsi', base - 120, 60),
      make('pairing', 'rice', 'Pairing: Tauri-Fenster-Spike', 'Discord', base + 30, 45),
      make('dentist', 'private', 'Zahnarzt Dr. Weber', 'Karl-Liebknecht-Str. 12', base + 150, 30),
      make('pizza', 'private', 'Pizza mit Lea & Tom', 'Pizzeria Fiore', base + 300, 120),
    ];
  }
  const plan: Record<number, CalendarEvent[]> = {
    [-1]: [make('standup', 'work', 'Daily Stand-up', 'Teams', 570, 15)],
    1: [make('planning', 'work', 'Sprint Planning', 'Raum 3.14', 600, 90), make('climbing', 'private', 'Klettern', 'Boulderhalle', 1110, 120)],
    2: [make('caldav', 'rice', 'CalDAV-Spike', '', 840, 120)],
    3: [make('retro', 'work', 'Retro', 'Teams', 900, 60), make('cinema', 'private', 'Kino: Dune', 'Passage Kinos', 1200, 170)],
    5: [{ ...make('birthday', 'private', 'Geburtstag Mama', '', 0, 1440), allDay: true }],
  };
  return plan[offset] ?? [];
}

/**
 * Initial tasks, with due dates relative to today.
 *
 * @returns Fresh task list.
 */
export function initialTasks(): Task[] {
  const today = new Date();
  const day = (offset: number) => isoDay(dayStart(today, offset));
  const task = (id: string, calendarId: string, title: string, due: string | null, done = false): Task => ({
    id, calendarId, title, due, done, completedAt: done ? new Date().toISOString() : null,
  });
  return [
    task('t1', 'rice', 'Island-Konzept auswählen', day(0)),
    task('t2', 'rice', 'Nextcloud-Zugang einrichten', day(1)),
    task('t3', 'private', 'Steuererklärung abgeben', day(-1)),
    task('t4', 'shopping', 'Hafermilch, Kaffee, Zitronen', day(0)),
    task('t5', 'private', 'Geburtstagsgeschenk für Mama', day(4)),
    task('t6', 'rice', 'Tauri-2-Doku zu Fenstern lesen', null),
    task('t7', 'rice', 'Wallpaper aussuchen', null, true),
    task('t8', 'private', 'Fahrrad zur Inspektion bringen', null, true),
  ];
}

/** Start menu of the simulated backend, with icons (null = Windows has none). */
export const LAUNCHER_APPS: Array<LauncherApp & { icon: string | null }> = [
  { id: 'Mozilla.Firefox', name: 'Firefox', launches: 41, icon: appIcon('#e66000', 'chat') },
  { id: 'Microsoft.VisualStudioCode', name: 'Visual Studio Code', launches: 37, icon: appIcon('#0078d4', 'branch') },
  { id: 'Spotify.Spotify', name: 'Spotify', launches: 12, icon: appIcon('#1db954', 'game') },
  { id: 'Microsoft.Windows.Explorer', name: 'Explorer', launches: 9, icon: appIcon('#f2b600', 'mail') },
  { id: 'Microsoft.WindowsTerminal_8wekyb3d8bbwe!App', name: 'Terminal', launches: 7, icon: null },
  { id: 'Discord.Discord', name: 'Discord', launches: 4, icon: appIcon('#5865f2', 'forum') },
  { id: 'Mozilla.Thunderbird', name: 'Thunderbird', launches: 2, icon: appIcon('#1373d9', 'mail') },
  { id: 'Microsoft.WindowsCalculator_8wekyb3d8bbwe!App', name: 'Rechner', launches: 0, icon: null },
  { id: 'windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel', name: 'Einstellungen', launches: 0, icon: null },
  { id: 'Obsidian.Obsidian', name: 'Obsidian', launches: 0, icon: appIcon('#7c3aed', 'calendar') },
  { id: 'Microsoft.Paint_8wekyb3d8bbwe!App', name: 'Paint', launches: 0, icon: null },
  { id: 'Valve.Steam', name: 'Steam', launches: 0, icon: appIcon('#1b2838', 'game') },
  { id: 'Microsoft.Office.WINWORD.EXE.15', name: 'Word', launches: 0, icon: appIcon('#185abd', 'mail') },
  { id: 'Microsoft.Windows.ControlPanel', name: 'Systemsteuerung', launches: 0, icon: null },
];

/** Notes and photos the simulated smart search knows, with the words that find them and photo previews. */
export const SMART_CORPUS: Array<SmartResult & { words: string; preview?: string }> = [
  {
    kind: 'note', path: 'C:\\Users\\me\\Documents\\Tresor\\Rezepte\\Brot.md', title: 'Sauerteigbrot', folder: 'Rezepte',
    heading: 'Backen', snippet: 'Über Nacht gehen lassen, dann bei 250 Grad mit Dampf backen und nach 15 Minuten auf 210 Grad stellen.', taken: null,
    words: 'brot backen sauerteig rezept ofen kochen essen',
  },
  {
    kind: 'note', path: 'C:\\Users\\me\\Documents\\Tresor\\Reisen\\Norwegen.md', title: 'Norwegen 2027', folder: 'Reisen',
    heading: 'Route › Lofoten', snippet: 'Fähre ab Bodø am Morgen nehmen, dann über Reine nach Å – unbedingt die Wanderung auf den Reinebringen.', taken: null,
    words: 'urlaub reise norwegen lofoten wandern berge fähre',
  },
  {
    kind: 'note', path: 'C:\\Users\\me\\Documents\\Tresor\\Projekte\\rice.md', title: 'rice – Ideen', folder: 'Projekte',
    heading: 'Launcher', snippet: 'Notizen und Fotos direkt im App-Starter finden, ohne ein eigenes Suchfenster zu öffnen.', taken: null,
    words: 'rice ideen launcher suche projekt island',
  },
  {
    kind: 'photo', path: 'C:\\Users\\me\\Pictures\\2026\\IMG_2041.jpg', title: 'IMG_2041.jpg', folder: '2026',
    heading: null, snippet: null, taken: '2026-08-12T14:03:00', preview: WALLPAPERS[0]?.url,
    words: 'berge urlaub wandern himmel natur norwegen see',
  },
  {
    kind: 'photo', path: 'C:\\Users\\me\\Pictures\\2026\\IMG_2107.jpg', title: 'IMG_2107.jpg', folder: '2026',
    heading: null, snippet: null, taken: '2026-09-03T19:41:00', preview: WALLPAPERS[2]?.url,
    words: 'abend stadt lichter brot markt essen',
  },
  {
    kind: 'photo', path: 'C:\\Users\\me\\Pictures\\Kater.png', title: 'Kater.png', folder: '',
    heading: null, snippet: null, taken: null, preview: WALLPAPERS[3]?.url,
    words: 'katze kater tier haustier',
  },
];

/** Files and folders the simulated Windows Search index knows, newest first. The first duplicates an Emberwick note. */
export const FILE_CORPUS: FileResult[] = [
  { kind: 'file', path: 'C:\\Users\\me\\Documents\\Tresor\\Rezepte\\Brot.md', name: 'Brot.md', location: 'Dokumente › Tresor › Rezepte', modified: '2026-12-20T09:12:00.000+01:00' },
  { kind: 'file', path: 'C:\\Users\\me\\Documents\\Steuer\\Rechnung Handwerker.pdf', name: 'Rechnung Handwerker.pdf', location: 'Dokumente › Steuer', modified: '2026-12-18T16:40:00.000+01:00' },
  { kind: 'folder', path: 'C:\\Users\\me\\Pictures\\Norwegen 2027', name: 'Norwegen 2027', location: 'Bilder', modified: '2026-11-30T20:05:00.000+01:00' },
  { kind: 'file', path: 'C:\\Users\\me\\Documents\\Reisen\\Norwegen Packliste.docx', name: 'Norwegen Packliste.docx', location: 'Dokumente › Reisen', modified: '2026-11-02T11:20:00.000+01:00' },
  { kind: 'file', path: 'C:\\Users\\me\\Downloads\\Brotbackautomat Anleitung.pdf', name: 'Brotbackautomat Anleitung.pdf', location: 'Downloads', modified: '2026-09-14T08:03:00.000+02:00' },
  { kind: 'folder', path: 'C:\\Users\\me\\Documents\\Steuer', name: 'Steuer', location: 'Dokumente', modified: '2026-08-01T10:00:00.000+02:00' },
  { kind: 'file', path: 'D:\\Projekte\\rice\\Ideen Schnellsuche.md', name: 'Ideen Schnellsuche.md', location: 'D: › Projekte › rice', modified: null },
];

/** Folders shared with rice at start of the simulated smart search. */
export const SMART_FOLDERS: SmartFolder[] = [
  { index: '78420129c992db41', path: 'C:\\Users\\me\\Documents\\Tresor', content: ['notes'], state: 'ready', notes: 1834, photos: null },
  { index: '9a1bd4e07c33f210', path: 'C:\\Users\\me\\Pictures', content: ['photos'], state: 'syncing', notes: null, photos: 4211 },
];

/** A clipboard entry of the simulated backend; pictures carry their preview. */
export type MockClip = Omit<ClipEntry, 'id' | 'time'> & { preview?: string };

const text = (value: string): MockClip => ({ kind: 'text', text: value, width: null, height: null, files: [] });
const files = (...names: string[]): MockClip => ({ kind: 'files', text: null, width: null, height: null, files: names });
const picture = (width: number, height: number, preview: string | undefined): MockClip => ({ kind: 'image', text: null, width, height, files: [], preview });

/** Clipboard history at start, newest first, with minutes since copying. */
export const CLIPBOARD: Array<MockClip & { minutesAgo: number }> = [
  { ...text('pnpm tauri build -- --target aarch64-pc-windows-msvc'), minutesAgo: 1 },
  { ...picture(1280, 800, WALLPAPERS[1]?.url), minutesAgo: 6 },
  { ...text('Treffen wir uns um 15 Uhr im Café am Markt?\nIch bringe die Entwürfe für die Island mit – und den Akku für die Kamera.'), minutesAgo: 14 },
  { ...files('Angebot_Dezember.pdf'), minutesAgo: 32 },
  { ...text('https://github.com/tauri-apps/tauri/releases'), minutesAgo: 47 },
  { ...files('Urlaub-01.jpg', 'Urlaub-02.jpg', 'Urlaub-03.jpg'), minutesAgo: 75 },
];

/** What the lab's "copy" adds, in turn. */
export const CLIP_POOL: MockClip[] = [
  text('Glas, Feder, Kurve: die drei Regler des Themes.'),
  picture(300, 300, COVERS.glasshouse),
  text('rice.exe --action pomodoro.start'),
  files('Screenshot Fehlerbild.png'),
];

/** Screenshots folder at start, newest first. */
export const SCREENSHOTS: Array<{ id: string; minutesAgo: number; preview: string | null }> = [
  { id: 'Screenshot 2026-12-22 141203.png', minutesAgo: 3, preview: WALLPAPERS[0]?.url ?? null },
  { id: 'Screenshot 2026-12-22 113045.png', minutesAgo: 160, preview: WALLPAPERS[2]?.url ?? null },
  { id: 'Screenshot 2026-12-21 194512.png', minutesAgo: 1100, preview: WALLPAPERS[3]?.url ?? null },
  { id: 'Screenshot 2026-12-20 090211.png', minutesAgo: 3000, preview: null },
];

/** Simulated processes (memory in bytes). */
export const PROCESSES: ProcessInfo[] = [
  { pid: 4120, name: 'firefox.exe', cpu: 6.2, memoryBytes: 1_930_000_000, iconUrl: null },
  { pid: 8812, name: 'Code.exe', cpu: 3.1, memoryBytes: 1_270_000_000, iconUrl: null },
  { pid: 9932, name: 'Discord.exe', cpu: 1.1, memoryBytes: 640_000_000, iconUrl: null },
  { pid: 7720, name: 'Spotify.exe', cpu: 1.4, memoryBytes: 440_000_000, iconUrl: null },
  { pid: 6604, name: 'steamwebhelper.exe', cpu: 0.9, memoryBytes: 545_000_000, iconUrl: null },
  { pid: 1288, name: 'explorer.exe', cpu: 0.4, memoryBytes: 189_000_000, iconUrl: null },
  { pid: 3004, name: 'rice-shell.exe', cpu: 0.6, memoryBytes: 101_000_000, iconUrl: null },
  { pid: 4, name: 'System', cpu: 0.3, memoryBytes: 8_000_000, iconUrl: null },
];

/** Installed fonts reported by the simulated backend. */
export const SYSTEM_FONTS = [
  'Arial', 'Bahnschrift', 'Calibri', 'Cambria', 'Candara', 'Cascadia Code', 'Cascadia Mono', 'Consolas',
  'Constantia', 'Corbel', 'Georgia', 'Segoe UI', 'Segoe UI Variable Display', 'Segoe UI Variable Text',
  'Sitka Text', 'Trebuchet MS', 'Verdana',
];
