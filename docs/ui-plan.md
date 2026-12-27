# UI-Plan: Einstellungsfenster und Schnellsuche

Logische Struktur der Oberfläche: was es gibt, wo es wohnt und warum. Jede UI-Änderung beginnt mit einem Abgleich mit
diesem Plan (Platzierungs-Check); passt etwas nirgends sauber hinein, wird der Plan zuerst erweitert. Gestaltung:
`DESIGN.md`. Stand: 27.12.2026, Anlass: smarte Suche (Emberwick) in der Schnellsuche und abschaltbare Tastenkürzel.

Umfang: Einstellungsfenster (`settings.html`) und Schnellsuche (Modus der Island). Island-Ansichten und Kontrollzentrum
sind in `DESIGN.md` §14 beschrieben und hier nur so weit erfasst, wie Einstellungen auf sie zeigen.

## 1. Bestand

### Einstellungsfenster (`web/src/settings/SettingsApp.svelte`, Navigation links, eine Seite pro Eintrag)

| Seite | Karte | Inhalt | Code |
|---|---|---|---|
| Darstellung | Theme | Theme-Galerie, Farbschema | `pages/AppearancePage.svelte:127` |
| | Anpassen | Editor pro Gruppe (Glas, Feder, Kurve …), Zurücksetzen, Speichern, Teilen | `:145–203` |
| Island | Verhalten | Automatisch ausblenden, Hervorlugen, Im Vollbild ausblenden, Vorschau beim Darüberfahren, Mausrad = Lautstärke | `pages/IslandPage.svelte:26–40` |
| | Mitteilungen | Windows-Banner ausblenden | `:45` |
| | Position | Monitor, Abstand oben, **Tastenkürzel Kontrollzentrum**, **Tastenkürzel Schnellsuche** (seit heute je mit Schalter) | `:56–96` |
| Kontrollzentrum | Kacheln (groß/klein), Bereiche | Reihenfolge, Sichtbarkeit | `pages/PanelPage.svelte:41–82` |
| | Zwischenablage | Verlauf, Screenshot-Vorschau | `:100–104` |
| Kalender & Aufgaben | Konto, Kalender | CalDAV-Konto, Kalenderliste, Vorlaufzeit für Erinnerungen | `pages/CalendarPage.svelte` |
| Timer & Wecker | Timer, Pomodoro | Ton, Lautstärke, Schlummern, Voreinstellungen; Pomodoro-Zeiten, Pausenmodus, Automatiken | `pages/TimersPage.svelte` |
| Coding-Agents | Agents, Sicherheit | Claude Code, OpenCode, Pi verbinden | `pages/AgentsPage.svelte` |
| Sprache | Sprache | Automatisch, Deutsch, Englisch | `pages/LanguagePage.svelte` |
| Über rice | rice | Version, Links, Autostart, Beenden | `pages/AboutPage.svelte` |

### Schnellsuche (`web/src/island/launcher/`)

| Element | Inhalt | Code |
|---|---|---|
| Suchfeld | Eingabe, Platzhalter „Apps und Befehle suchen“ | `LauncherView.svelte:93` |
| Trefferliste | bis 7 Zeilen: Apps des Startmenüs und rice-Befehle (Pomodoro, Timer aus Zahl, Kontrollzentrum, Einstellungen, Medien, Nicht stören, Sperren, Energie sparen), gemischt nach Passgenauigkeit | `search.ts`, `commands.ts` |
| Hinweise | „Nichts gefunden“, „… ließ sich nicht starten“ | `LauncherView.svelte:113,140` |

### Neu im Backend, noch ohne Oberfläche

`smart_status`, `smart_search`, `smart_open`, `smart_thumbnail`, `smart_add_folder`, `smart_remove_folder` und die
Einstellung `launcher.smartSearch` (`contract.ts`, `BACKEND.md` „Smarte Suche (Emberwick)“).

## 2. Nutzer und Ziele

Ein Nutzer, der rice täglich als Ersatz für Taskleiste und Startmenü nutzt. Hauptaufgaben im Einstellungsfenster:

1. Aussehen festlegen (Theme, Anpassen).
2. Bestimmen, was die Island tut und zeigt.
3. Das Kontrollzentrum zusammenstellen.
4. Dinge schnell öffnen: Tastenkürzel wählen oder abschalten (z. B. weil ein anderes Programm Alt+Leertaste braucht).
5. **Neu:** Notizen und Fotos in der Schnellsuche finden: Emberwick verbinden, Ordner freigeben, sehen, ob es läuft.
6. Dienste verbinden (Kalender, Coding-Agents), Timer einstellen, Sprache, App-Verwaltung.

In der Schnellsuche: tippen → App, Befehl, **neu:** Notiz oder Foto öffnen, alles mit der Tastatur.

## 3. Besitz und Grenzen

- **Emberwick besitzt** Modelle, Indizes, Zustimmungen und seine eigenen Einstellungen (Module an/aus, Tempo).
  rice zeigt davon nur den Zustand und verweist für alles andere auf Emberwick; es kopiert keine Emberwick-Schalter.
- **rice besitzt** die Frage, *ob* die Schnellsuche Emberwick fragt (`launcher.smartSearch`), und welche Ordner es rice
  freigibt (die Freigabe ist an rice gebunden; Emberwick bestätigt sie im eigenen Dialog).
- Tastenkürzel gehören zu dem, was sie öffnen.

## 4. Ein Ort pro Ding

| Ding | Einziger Ort zum Ändern | Wird außerdem gezeigt |
|---|---|---|
| Tastenkürzel Schnellsuche (Text + an/aus) | Seite **Tastenkürzel** | – |
| Tastenkürzel Kontrollzentrum (Text + an/aus) | Seite **Tastenkürzel** | – |
| Dateien nach Namen finden (an/aus) | Seite Schnellsuche › Dateien nach Namen | – |
| Mit Emberwick verbinden (Opt-in) | Seite Schnellsuche › Notizen und Fotos | – |
| Ordnerfreigaben für rice | Seite Schnellsuche › Notizen und Fotos | Emberwick Runtime › Freigaben (gehört Emberwick, entziehen geht dort auch) |
| Emberwick-Module, Modelle | Emberwick Runtime (fremdes Produkt) | rice zeigt nur Emberwicks Problemtext |

## 5. Gruppierung und Navigation

**Eigene Seite „Schnellsuche“** in der Navigation, zwischen „Kontrollzentrum“ und „Kalender & Aufgaben“, Icon `search`.
Begründung: Die Schnellsuche bekommt mit Emberwick eigene Inhalte (Quellen, Freigaben, Zustände), und weitere Quellen
sind absehbar (§8). Auf der Island-Seite würde sie die Karte „Position“ sprengen, auf der ihr Kürzel bisher nur zufällig lag.

Navigation: Darstellung, Island, Kontrollzentrum, **Schnellsuche (neu)**, **Tastenkürzel (neu)**, Kalender & Aufgaben,
Timer & Wecker, Coding-Agents, Sprache, Über rice.

```
Schnellsuche                          (Icon search)
├─ Dateien nach Namen                (Quelle „Windows-Suche“, lokal; Schalter „Dateien und Ordner finden“, Standard an)
└─ Notizen und Fotos                 (Quelle „Emberwick“; weitere Quellen kommen als Karten dazu)
    ├─ Notizen und Fotos finden (an/aus, im Kopf der Karte)
    ├─ Zustand: prüft | nicht installiert | antwortet nicht | Problem von Emberwick | bereit
    ├─ Freigegebene Ordner (Liste: Pfad, Art, Zustand, Anzahl, Freigabe beenden)
    └─ [Notizordner freigeben …] [Fotoordner freigeben …]

Tastenkürzel                         (Icon keyboard)
└─ Eine Liste aller globalen Kürzel: Aktion · Tastenfeld · an/aus · Hinweis bei Doppelbelegung oder wenn ein
   anderes Programm die Kombination hält (mit „Erneut versuchen“)
    ├─ Kontrollzentrum öffnen  [Super+Alt+Space]
    └─ Schnellsuche öffnen      [Alt+Space]

Island › Position
└─ nur noch Monitor und Abstand oben
```

Begründung für die Seite Tastenkürzel: Der Nutzer denkt von „den Shortcuts“ aus („Alt+Leertaste ist belegt, ich will
es abschalten“), nicht von der Funktion. Drei weitere Kürzel sind absehbar (§8), und Doppelbelegungen sieht man nur in
einer gemeinsamen Liste. Die Seiten der Funktionen bekommen kein zweites Eingabefeld.

**In der Schnellsuche** bleiben Apps und Befehle oben. Ergebnisse der smarten Suche kommen nur **darunter** dazu und
verschieben nie eine schon sichtbare Zeile, damit Enter sofort öffnet, was man gesehen hat:

- Erfüllt die Eingabe die Bedingungen der smarten Suche (verbunden, ab 3 Zeichen, kein Befehl wie
  „25 min“), zeigt die Liste gleich von Anfang an höchstens 4 Apps und Befehle; sonst wie heute bis 7. Die Grenze steht
  also fest, bevor Ergebnisse eintreffen, und nichts verschwindet später.
- Darunter die Gruppe **Dateien** (bis 3 Zeilen: Name, darunter grau Ort › Unterordner · Änderungsdatum; ohne was
  Emberwick als Notiz oder Foto zeigt), dann die Gruppe **Notizen** (bis 2 Zeilen: Titel, darunter grau Ordner ›
  Überschrift · Ausschnitt) und die Gruppe **Fotos** (bis 3 als Reihe aus Miniaturen), je mit kleiner Überschrift.
  Die Grenze von 4 Apps gilt, sobald eine dieser Quellen an ist. Notizen und Fotos erscheinen erst, wenn die Dateien
  da sind (die Windows-Suche antwortet in Millisekunden), damit nichts Sichtbares rutscht.
- Abfrage 250 ms nach dem letzten Tastendruck; Antworten auf eine ältere Eingabe werden verworfen.
- Tastatur: ↑/↓ durch alle Zeilen, Tab/Umschalt+Tab springt zur nächsten/vorigen Gruppe, Enter öffnet.

## 6. Begriffe

| Begriff | Bedeutung | Nicht |
|---|---|---|
| Schnellsuche | Suchmodus der Island (Alt+Leertaste); findet Apps, Befehle, Dateien nach Namen und, mit Emberwick, Notizen und Fotos | App-Starter (alter Name), Launcher, Startmenü, „Spotlight“ (Marke von Apple, unter Windows außerdem der Name von „Windows-Blickpunkt“) |
| Notizen und Fotos | was die smarte Suche findet, Kartentitel; in der Schnellsuche die Gruppen **Notizen** und **Fotos** | „Smarte Suche“ als Überschrift (bleibt Beschreibung im Hinweis: „findet Notizen und Fotos nach Bedeutung“) |
| Dateien nach Namen | Kartentitel der Quelle Windows-Suche; in der Schnellsuche die Gruppe **Dateien** | Dateisuche, Volltextsuche (der Inhalt wird nicht durchsucht) |
| Ordnerzustände | Neu, Wartet, Wird eingelesen, Wartet auf das Netzteil, Bereit | indexiert, synchronisiert |
| Tastenkürzel | globale Tastenkombination | Shortcut, Hotkey |
| Emberwick | das Programm, das sucht (Eigenname) | KI-Laufzeit, Runtime (nur in Emberwicks eigenen Texten) |
| freigeben / Freigabe beenden | Ordner für rice durchsuchbar machen / wieder entziehen | hinzufügen, löschen (es wird nichts gelöscht) |
| an / aus | Schalter: wird benutzt / nicht | aktiv, sichtbar |

Deutsch und Englisch vollständig (Paritätstest).

## 7. Zustände

### Seite Schnellsuche › Notizen und Fotos

| Zustand | Sieht der Nutzer | Weiter mit |
|---|---|---|
| Lädt (`smart_status` läuft) | Zeile „Emberwick wird gefragt …“ mit Fortschritt | – |
| Aus (Standard, Opt-in) | Erklärung, Link „Emberwick auf GitHub“, Schalter „Mit Emberwick verbinden“; rice spricht Emberwick nicht an | Schalter an |
| Nicht installiert | „Emberwick ist nicht installiert“ | Knopf „Emberwick auf GitHub“ (https, `shell_open`-Whitelist), „Erneut prüfen“ |
| Antwortet nicht | „Emberwick antwortet nicht.“ | Knopf „Erneut versuchen“ |
| Problem (Modelle fehlen u. a.) | Banner mit Emberwicks eigenem Text | Hinweis, das in „Emberwick Runtime“ zu beheben; „Erneut prüfen“ |
| Bereit, keine Ordner | Leerer Zustand: „Gib rice einen Notiz- oder Fotoordner frei.“ | die beiden Freigabe-Knöpfe |
| Bereit, mit Ordnern | Liste; je Ordner „bereit · 1 834 Notizen“, „wird eingelesen“, „wartet auf das Netzteil“, „neu“ | Freigabe beenden (Icon-Knopf) |
| Freigabe läuft (bis 2 min) | Knopf zeigt Fortschritt, „Bitte im Fenster von Emberwick bestätigen …“ | Emberwick-Dialog |
| Freigabe abgelehnt | sachlich „Nicht freigegeben“ | erneut freigeben |
| Keine Antwort (2 min) | „Keine Antwort von Emberwick“ | erneut freigeben |
| Ordner nicht erlaubt | „Diesen Ordner gibt Emberwick nicht frei“ (z. B. Laufwerk, Systemordner) | anderen Ordner wählen |
| Emberwick-Verwaltung fehlt | „Emberwick ist unvollständig installiert“ | Link zu Emberwick auf GitHub |
| Freigabe beenden | Bestätigung in der Zeile, dann verschwindet sie | – |

### Seite Schnellsuche › Dateien nach Namen

| Zustand | Sieht der Nutzer | Weiter mit |
|---|---|---|
| An (Standard) | Erklärung, Schalter an, Hinweis was draußen bleibt | – |
| Aus | dieselbe Karte, Schalter aus; keine Gruppe „Dateien“ | Schalter an |
| Windows-Suche aus | nicht eigens angezeigt: der Hinweis sagt „Ohne Windows-Suche erscheinen einfach keine Dateien“ | (offen, §8) |

### Seite Tastenkürzel

| Zustand | Sieht der Nutzer | Weiter mit |
|---|---|---|
| Alle Kürzel registriert oder aus | nur die Liste | – |
| Beide Kürzel gleich | Warnung „Beide Aktionen haben dieselbe Tastenkombination“ | eine ändern oder abschalten |
| Kombination belegt (anderes Programm, z. B. Emberwick auf Alt+Leertaste) | Warnung „Alt+Space ist schon belegt – … funktioniert so nicht“, Erklärung | andere Kombination wählen, im anderen Programm abschalten, „Erneut versuchen“ |
| Keine Kombination („Strg+Ä+K“) | Fehler mit der Schreibweise | Text korrigieren |

rice ändert keine Einstellungen anderer Programme; es sagt nur, wo man es löst.

### Schnellsuche, Gruppe „Dateien“

| Zustand | Sieht der Nutzer |
|---|---|
| Aus, unter 3 Zeichen, Befehlseingabe | keine Gruppe, keine Abfrage |
| Sucht länger als 300 ms und noch keine Gruppe der Quellen sichtbar | „Sucht …“ |
| Treffer | Gruppe Dateien (bis 3), Enter öffnet mit der Standard-App, einen Ordner im Explorer |
| Keine Treffer, Windows-Suche aus | keine Gruppe |
| Öffnen fehlgeschlagen | bestehender Hinweis „… ließ sich nicht öffnen“ |

### Schnellsuche, Gruppe „Notizen und Fotos“

| Zustand | Sieht der Nutzer |
|---|---|
| Aus, nicht installiert, keine Ordner, unter 3 Zeichen, Befehlseingabe | keine Gruppe, keine Abfrage (wie heute) |
| Sucht, die ersten 300 ms | nichts |
| Sucht länger (erstes Laden der Modelle) | Überschrift „Notizen“ mit einer Platzhalterzeile; nach 1,5 s „Smarte Suche startet …“ |
| Treffer | Gruppen Notizen und Fotos |
| Keine Treffer | keine Gruppe; „Nichts gefunden“ nur, wenn auch Apps und Befehle leer sind |
| Emberwick antwortet nicht (nur wenn verbunden) | eine gedämpfte Hinweiszeile, einmal pro Öffnen der Schnellsuche; Enter öffnet Einstellungen › Schnellsuche |
| Öffnen fehlgeschlagen | bestehender Hinweis „… ließ sich nicht starten“ |

## 8. Vorausschau

| Wahrscheinlich als Nächstes | Platz |
|---|---|
| Rechner, Websuche, Zwischenablage durchsuchen | je eine weitere Karte (Quelle) auf der Seite Schnellsuche und eine weitere Gruppe in der Schnellsuche (Dateien nach Namen ist so gebaut) |
| Zustand der Windows-Suche (Dienst aus) | Banner in der Karte „Dateien nach Namen“ mit Link zu den Windows-Einstellungen |
| „Im Ordner zeigen“ für Dateien | zweite Aktion in der Zeile (Umschalt+Enter) |
| Text in Screenshots finden (Emberwick-OCR) | Karte „Notizen und Fotos“ → eigene Quelle „Screenshots“ auf derselben Seite |
| Diktieren ins Suchfeld (Emberwick-Spracherkennung) | Seite Schnellsuche › Öffnen (Mikrofon-Kürzel), Mikrofon-Icon im Suchfeld |
| Tastenkürzel für Zwischenablage, Screenshots, Pomodoro | weitere Zeilen auf der Seite Tastenkürzel |
| Weitere Quellen in der Schnellsuche | im Code eine Registry der Quellen (Gruppe, Rang, Grenze, sofort oder langsam), wie bei den Island-Aktivitäten; in den Einstellungen je eine Karte |
| Rechner, Antwort auf „25 min“ | eine Antwortzeile ganz oben in der Schnellsuche (keine App, die startet) |
| Zweiter Nutzer von Emberwick (Texterkennung, Diktat) | dann Zustand und Ordner auf eine eigene Seite „Emberwick“ ziehen; auf der Seite Schnellsuche bleibt nur der Schalter. Den Zustandsblock deshalb gleich als eigene Komponente bauen |
| Zwischenablage durchsuchen | Quelle in der Schnellsuche (nur Schalter); Verlauf und Vorschau bleiben im Kontrollzentrum |
| Befehl „Notizordner freigeben“ in der Schnellsuche | öffnet Einstellungen › Schnellsuche (`window_open_settings { page: 'launcher' }`) |

Die Seite Schnellsuche ist eine Liste von Quellen; neue Quellen kommen als Karten hinzu, ohne Bestehendes zu verschieben.

## 9. Querverweise

| Von | Nach | Linktext |
|---|---|---|
| Schnellsuche, Befehl „Einstellungen von rice öffnen“ | Einstellungen, Startseite (wie heute) | – |
| Seite Schnellsuche, nicht installiert | https://github.com/johnnyjack123/emberwick | „Emberwick auf GitHub ansehen“ |
| Seite Schnellsuche, Problem | Emberwick Runtime (nur als Text, rice startet sie nicht) | „In Emberwick Runtime beheben“ |
| (Vorausschau) Schnellsuche-Befehl | Einstellungen › Schnellsuche | „Notizordner freigeben“ |

## 10. Umzugsplan

| Ding | Bisher | Neu | Warum | Datenmigration |
|---|---|---|---|---|
| Tastenkürzel Schnellsuche | Island › Position | Tastenkürzel | eine Liste aller Kürzel, Doppelbelegungen sichtbar | nein (`island.launcherHotkey`, `…Enabled` bleiben) |
| Tastenkürzel Kontrollzentrum | Island › Position | Tastenkürzel | dito | nein (`island.hotkey`, `…Enabled` bleiben) |
| Monitor, Abstand oben | Island › Position | bleibt | Platzierung der Island | – |
| alle übrigen Einträge aus §1 | – | bleiben | – | – |
| Notizen und Fotos (neu) | – | Schnellsuche › Notizen und Fotos; Gruppe in der Schnellsuche | §5 | neu: `launcher.smartSearch` |
| Dateien nach Namen (neu) | – | Schnellsuche › Dateien nach Namen; Gruppe in der Schnellsuche | §5, Wunsch des Nutzers | neu: `launcher.files` (Standard an) |

## 11. Phasen

1. Backend und Contract (erledigt: Commands, Mock, Tastenkürzel-Schalter).
2. Seiten Schnellsuche und Tastenkürzel, Kürzel umziehen, Galerie-Einträge.
3. Gruppe „Notizen und Fotos“ in der Schnellsuche mit Miniaturen, Galerie-Einträge.
4. Vorausschau nach Bedarf.

## Abgleich mit der unabhängigen Prüfung (26.12.2026)

Ein frischer Agent bekam nur Bestand und Ziele. Übereinstimmend: eigene Seite Schnellsuche für die smarte Suche,
Emberwick-Einstellungen nur verlinken, Ergebnisse nur unterhalb der Apps, Kürzel raus aus „Position“, Zwischenablage
bleibt im Kontrollzentrum. Abweichungen und Entscheidung:

| Thema | Erster Entwurf | Prüfung | Entschieden |
|---|---|---|---|
| Tastenkürzel | Karte „Öffnen“ auf der Seite der Funktion | eigene Seite, eine Liste | eigene Seite (Nutzer, 27.12.) |
| Grenzen in der Schnellsuche | 7 Apps + 3 Notizen + 3 Fotos | 3 + 2 + 2, insgesamt 7 | 4 Apps (fest ab Beginn der Eingabe) + 2 Notizen + 3 Fotos; die Grenze darf nicht erst beim Eintreffen der Ergebnisse sinken |
| Fehler in der Schnellsuche | nur Log | eine Hinweiszeile pro Sitzung | Hinweiszeile pro Besuch, nur wenn verbunden; ohne Opt-in kein Werben in der Schnellsuche |
| Fotos | Miniaturreihe | Zeilen mit Miniatur als Icon | Miniaturreihe (Nutzer); ↑/↓ gehen sie in Lesereihenfolge durch, ←/→ bleiben fürs Suchfeld |
| Name | App-Starter | Starter (macht mehr als Apps) | „Schnellsuche“ / „Quick search“ (Nutzer wollte etwas wie „Spotlight“, das ist vergeben) |
| Quellen-Karte mit Apps/Befehle an/aus | – | vorgeschlagen | nicht gebaut (nicht gewünscht); Platz in §8 |

## Entscheidungen des Nutzers (27.12.2026)

1. Tastenkürzel: eigene Seite „Tastenkürzel“.
2. Fotos: Reihe aus Miniaturen.
3. Name: etwas wie „Spotlight“ → „Schnellsuche“ / „Quick search“ (Spotlight ist eine Marke von Apple und unter Windows
   der englische Name von „Windows-Blickpunkt“). Der Name steht nur in `de.ts`/`en.ts`.
4. Emberwick ist **Opt-in**: Standard aus, ohne Zustimmung keine Abfrage, die Schnellsuche arbeitet wie bisher. Das
   Backend prüft das selbst. Ist der Schalter aus, zeigt die Karte nur Erklärung, Link und Schalter (keine Ordnerliste:
   sie bräuchte eine Abfrage).
5. Link zum Repo von Emberwick in den Einstellungen.

## Stand (27.12.2026)

- Gebaut: Phasen 1–3. Seiten Schnellsuche (`settings/pages/LauncherPage.svelte`, Karte `settings/SmartSearchCard.svelte`)
  und Tastenkürzel (`settings/pages/ShortcutsPage.svelte`, mit Hinweis bei Doppelbelegung); Kürzel aus Island › Position
  entfernt; Gruppen Notizen und Fotos in `island/launcher/LauncherView.svelte` (Logik in `smart.ts`, getestet);
  Galerie-Einträge für alle Zustände.
- Geändert gegenüber dem Plan: Die Grenze von 4 Apps gilt, sobald verbunden (nicht erst mit freigegebenen Ordnern –
  das wüsste die Schnellsuche nur über eine zusätzliche Abfrage). Der Hinweis „wird noch eingelesen“ an der
  Gruppenüberschrift fehlt aus demselben Grund (Platz in §8).
- Offen (Vorausschau ohne Inhalt): weitere Quellen, Antwortzeile oben, Seite „Emberwick“ beim zweiten Nutzer, Befehl
  „Notizordner freigeben“.

## Nachtrag: Dateien nach Namen (27.12.2026)

Platzprüfung: passt in den Platz aus §8 („je eine weitere Karte auf der Seite Schnellsuche und eine weitere Gruppe“).
Der Nutzer hat es sich gewünscht; Emberwick findet Dateinamen nur in seinem eigenen Suchfenster, nicht über die
Schnittstelle, die rice nutzt. Gebaut: Karte „Dateien nach Namen“ (`settings/FileSearchCard.svelte`) vor der Karte
„Notizen und Fotos“ (lokal und ohne Einrichtung, also zuerst), Gruppe „Dateien“ zwischen Apps und Notizen
(`island/launcher/sources.ts`, vorher `smart.ts`, getestet), Galerie-Einträge. Standard an, weil nichts das Gerät
verlässt und Windows dieselben Treffer im Startmenü zeigt.
