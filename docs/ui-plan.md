# UI-Plan: Einstellungsfenster und App-Starter

Logische Struktur der Oberfläche: was es gibt, wo es wohnt und warum. Jede UI-Änderung beginnt mit einem Abgleich mit
diesem Plan (Platzierungs-Check); passt etwas nirgends sauber hinein, wird der Plan zuerst erweitert. Gestaltung:
`DESIGN.md`. Stand: 26.12.2026, Anlass: smarte Suche (Emberwick) im App-Starter und abschaltbare Tastenkürzel.

Umfang: Einstellungsfenster (`settings.html`) und App-Starter (Modus der Island). Island-Ansichten und Kontrollzentrum
sind in `DESIGN.md` §14 beschrieben und hier nur so weit erfasst, wie Einstellungen auf sie zeigen.

## 1. Bestand

### Einstellungsfenster (`web/src/settings/SettingsApp.svelte`, Navigation links, eine Seite pro Eintrag)

| Seite | Karte | Inhalt | Code |
|---|---|---|---|
| Darstellung | Theme | Theme-Galerie, Farbschema | `pages/AppearancePage.svelte:127` |
| | Anpassen | Editor pro Gruppe (Glas, Feder, Kurve …), Zurücksetzen, Speichern, Teilen | `:145–203` |
| Island | Verhalten | Automatisch ausblenden, Hervorlugen, Im Vollbild ausblenden, Vorschau beim Darüberfahren, Mausrad = Lautstärke | `pages/IslandPage.svelte:26–40` |
| | Mitteilungen | Windows-Banner ausblenden | `:45` |
| | Position | Monitor, Abstand oben, **Tastenkürzel Kontrollzentrum**, **Tastenkürzel App-Starter** (seit heute je mit Schalter) | `:56–96` |
| Kontrollzentrum | Kacheln (groß/klein), Bereiche | Reihenfolge, Sichtbarkeit | `pages/PanelPage.svelte:41–82` |
| | Zwischenablage | Verlauf, Screenshot-Vorschau | `:100–104` |
| Kalender & Aufgaben | Konto, Kalender | CalDAV-Konto, Kalenderliste, Vorlaufzeit für Erinnerungen | `pages/CalendarPage.svelte` |
| Timer & Wecker | Timer, Pomodoro | Ton, Lautstärke, Schlummern, Voreinstellungen; Pomodoro-Zeiten, Pausenmodus, Automatiken | `pages/TimersPage.svelte` |
| Coding-Agents | Agents, Sicherheit | Claude Code, OpenCode, Pi verbinden | `pages/AgentsPage.svelte` |
| Sprache | Sprache | Automatisch, Deutsch, Englisch | `pages/LanguagePage.svelte` |
| Über rice | rice | Version, Links, Autostart, Beenden | `pages/AboutPage.svelte` |

### App-Starter (`web/src/island/launcher/`)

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
5. **Neu:** Notizen und Fotos im App-Starter finden: Emberwick verbinden, Ordner freigeben, sehen, ob es läuft.
6. Dienste verbinden (Kalender, Coding-Agents), Timer einstellen, Sprache, App-Verwaltung.

Im App-Starter: tippen → App, Befehl, **neu:** Notiz oder Foto öffnen, alles mit der Tastatur.

## 3. Besitz und Grenzen

- **Emberwick besitzt** Modelle, Indizes, Zustimmungen und seine eigenen Einstellungen (Module an/aus, Tempo).
  rice zeigt davon nur den Zustand und verweist für alles andere auf Emberwick; es kopiert keine Emberwick-Schalter.
- **rice besitzt** die Frage, *ob* der App-Starter Emberwick fragt (`launcher.smartSearch`), und welche Ordner es rice
  freigibt (die Freigabe ist an rice gebunden; Emberwick bestätigt sie im eigenen Dialog).
- Tastenkürzel gehören zu dem, was sie öffnen.

## 4. Ein Ort pro Ding

| Ding | Einziger Ort zum Ändern | Wird außerdem gezeigt |
|---|---|---|
| Tastenkürzel App-Starter (Text + an/aus) | Seite **Tastenkürzel** (Vorschlag, offene Frage 1) | – |
| Tastenkürzel Kontrollzentrum (Text + an/aus) | Seite **Tastenkürzel** (Vorschlag, offene Frage 1) | – |
| Smarte Suche an/aus | Seite App-Starter › Notizen und Fotos | – |
| Ordnerfreigaben für rice | Seite App-Starter › Notizen und Fotos | Emberwick Runtime › Freigaben (gehört Emberwick, entziehen geht dort auch) |
| Emberwick-Module, Modelle | Emberwick Runtime (fremdes Produkt) | rice zeigt nur Emberwicks Problemtext |

## 5. Gruppierung und Navigation (Vorschlag)

**Eigene Seite „App-Starter“** in der Navigation, zwischen „Kontrollzentrum“ und „Kalender & Aufgaben“, Icon `search`.
Begründung: Der App-Starter bekommt mit Emberwick eigene Inhalte (Quellen, Freigaben, Zustände), und weitere Quellen
sind absehbar (§8). Auf der Island-Seite würde er die Karte „Position“ sprengen, auf der er heute nur zufällig liegt.

Navigation: Darstellung, Island, Kontrollzentrum, **App-Starter (neu)**, **Tastenkürzel (neu)**, Kalender & Aufgaben,
Timer & Wecker, Coding-Agents, Sprache, Über rice.

```
App-Starter                          (Icon search)
└─ Notizen und Fotos                 (Quelle „Emberwick“; weitere Quellen kommen als Karten dazu)
    ├─ Notizen und Fotos finden (an/aus, im Kopf der Karte)
    ├─ Zustand: prüft | nicht installiert | antwortet nicht | Problem von Emberwick | bereit
    ├─ Freigegebene Ordner (Liste: Pfad, Art, Zustand, Anzahl, Freigabe beenden)
    └─ [Notizordner freigeben …] [Fotoordner freigeben …]

Tastenkürzel                         (Icon keyboard)
└─ Eine Liste aller globalen Kürzel: Aktion · Tastenfeld · an/aus · Hinweis bei Doppelbelegung
    ├─ Kontrollzentrum öffnen  [Super+Alt+Space]
    └─ App-Starter öffnen      [Alt+Space]

Island › Position
└─ nur noch Monitor und Abstand oben
```

Begründung für die Seite Tastenkürzel: Der Nutzer denkt von „den Shortcuts“ aus („Alt+Leertaste ist belegt, ich will
es abschalten“), nicht von der Funktion. Drei weitere Kürzel sind absehbar (§8), und Doppelbelegungen sieht man nur in
einer gemeinsamen Liste. Die Seiten der Funktionen bekommen kein zweites Eingabefeld.

**Im App-Starter** bleiben Apps und Befehle oben. Ergebnisse der smarten Suche kommen nur **darunter** dazu und
verschieben nie eine schon sichtbare Zeile, damit Enter sofort öffnet, was man gesehen hat:

- Erfüllt die Eingabe die Bedingungen der smarten Suche (an, Ordner freigegeben, ab 3 Zeichen, kein Befehl wie
  „25 min“), zeigt die Liste gleich von Anfang an höchstens 4 Apps und Befehle; sonst wie heute bis 7. Die Grenze steht
  also fest, bevor Ergebnisse eintreffen, und nichts verschwindet später.
- Darunter die Gruppe **Notizen** (bis 2 Zeilen: Titel, darunter grau Ordner › Überschrift · Ausschnitt) und die
  Gruppe **Fotos** (bis 3, Darstellung: offene Frage 2), je mit kleiner Überschrift.
- Abfrage 250 ms nach dem letzten Tastendruck; Antworten auf eine ältere Eingabe werden verworfen.
- Tastatur: ↑/↓ durch alle Zeilen, Tab/Umschalt+Tab springt zur nächsten/vorigen Gruppe, Enter öffnet.

## 6. Begriffe

| Begriff | Bedeutung | Nicht |
|---|---|---|
| App-Starter | Suchmodus der Island (Alt+Leertaste) | Launcher, Startmenü |
| Notizen und Fotos | was die smarte Suche findet, Kartentitel; im App-Starter die Gruppen **Notizen** und **Fotos** | „Smarte Suche“ als Überschrift (bleibt Beschreibung im Hinweis: „findet Notizen und Fotos nach Bedeutung“) |
| Ordnerzustände | Neu, Wartet, Wird eingelesen, Wartet auf das Netzteil, Bereit | indexiert, synchronisiert |
| Tastenkürzel | globale Tastenkombination | Shortcut, Hotkey |
| Emberwick | das Programm, das sucht (Eigenname) | KI-Laufzeit, Runtime (nur in Emberwicks eigenen Texten) |
| freigeben / Freigabe beenden | Ordner für rice durchsuchbar machen / wieder entziehen | hinzufügen, löschen (es wird nichts gelöscht) |
| an / aus | Schalter: wird benutzt / nicht | aktiv, sichtbar |

Deutsch und Englisch vollständig (Paritätstest).

## 7. Zustände

### Seite App-Starter › Notizen und Fotos

| Zustand | Sieht der Nutzer | Weiter mit |
|---|---|---|
| Lädt (`smart_status` läuft) | Zeile „Emberwick wird gefragt …“ mit Fortschritt | – |
| Nicht installiert | Erklärung, was Emberwick ist; Schalter aus und deaktiviert | Knopf „Emberwick auf GitHub ansehen“ (https, `shell_open`-Whitelist) |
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
| Schalter aus | Ordnerliste bleibt sichtbar und bedienbar (Freigaben sind unabhängig vom Schalter) | Schalter an |

### App-Starter, Gruppe „Notizen und Fotos“

| Zustand | Sieht der Nutzer |
|---|---|
| Aus, nicht installiert, keine Ordner, unter 3 Zeichen, Befehlseingabe | keine Gruppe, keine Abfrage (wie heute) |
| Sucht, die ersten 300 ms | nichts |
| Sucht länger (erstes Laden der Modelle) | Überschrift „Notizen“ mit einer Platzhalterzeile; nach 1,5 s „Smarte Suche startet …“ |
| Treffer | Gruppen Notizen und Fotos |
| Treffer, Ordner werden noch eingelesen | Hinweis „wird noch eingelesen“ an der Gruppenüberschrift |
| Keine Treffer | keine Gruppe; „Nichts gefunden“ nur, wenn auch Apps und Befehle leer sind |
| Emberwick antwortet nicht oder meldet ein Problem (nur wenn Ordner freigegeben sind) | eine gedämpfte Hinweiszeile, einmal pro Öffnen des App-Starters; Enter öffnet Einstellungen › App-Starter |
| Öffnen fehlgeschlagen | bestehender Hinweis „… ließ sich nicht starten“ |

## 8. Vorausschau

| Wahrscheinlich als Nächstes | Platz |
|---|---|
| Dateien nach Namen finden, Rechner, Websuche, Zwischenablage durchsuchen | je eine weitere Karte (Quelle) auf der Seite App-Starter und eine weitere Gruppe im App-Starter |
| Text in Screenshots finden (Emberwick-OCR) | Karte „Notizen und Fotos“ → eigene Quelle „Screenshots“ auf derselben Seite |
| Diktieren ins Suchfeld (Emberwick-Spracherkennung) | Seite App-Starter › Öffnen (Mikrofon-Kürzel), Mikrofon-Icon im Suchfeld |
| Tastenkürzel für Zwischenablage, Screenshots, Pomodoro | weitere Zeilen auf der Seite Tastenkürzel |
| Weitere Quellen im App-Starter | im Code eine Registry der Quellen (Gruppe, Rang, Grenze, sofort oder langsam), wie bei den Island-Aktivitäten; in den Einstellungen je eine Karte |
| Rechner, Antwort auf „25 min“ | eine Antwortzeile ganz oben im App-Starter (keine App, die startet) |
| Zweiter Nutzer von Emberwick (Texterkennung, Diktat) | dann Zustand und Ordner auf eine eigene Seite „Emberwick“ ziehen; auf der Seite App-Starter bleibt nur der Schalter. Den Zustandsblock deshalb gleich als eigene Komponente bauen |
| Zwischenablage durchsuchen | Quelle im App-Starter (nur Schalter); Verlauf und Vorschau bleiben im Kontrollzentrum |
| Befehl „Notizordner freigeben“ im App-Starter | öffnet Einstellungen › App-Starter (`window_open_settings { page: 'launcher' }`) |

Die Seite App-Starter ist eine Liste von Quellen; neue Quellen kommen als Karten hinzu, ohne Bestehendes zu verschieben.

## 9. Querverweise

| Von | Nach | Linktext |
|---|---|---|
| App-Starter, Befehl „Einstellungen von rice öffnen“ | Einstellungen, Startseite (wie heute) | – |
| Seite App-Starter, nicht installiert | https://github.com/johnnyjack123/emberwick | „Emberwick auf GitHub ansehen“ |
| Seite App-Starter, Problem | Emberwick Runtime (nur als Text, rice startet sie nicht) | „In Emberwick Runtime beheben“ |
| (Vorausschau) App-Starter-Befehl | Einstellungen › App-Starter | „Notizordner freigeben“ |

## 10. Umzugsplan

| Ding | Bisher | Neu | Warum | Datenmigration |
|---|---|---|---|---|
| Tastenkürzel App-Starter | Island › Position | Tastenkürzel | eine Liste aller Kürzel, Doppelbelegungen sichtbar | nein (`island.launcherHotkey`, `…Enabled` bleiben) |
| Tastenkürzel Kontrollzentrum | Island › Position | Tastenkürzel | dito | nein (`island.hotkey`, `…Enabled` bleiben) |
| Monitor, Abstand oben | Island › Position | bleibt | Platzierung der Island | – |
| alle übrigen Einträge aus §1 | – | bleiben | – | – |
| Notizen und Fotos (neu) | – | App-Starter › Notizen und Fotos; Gruppe im App-Starter | §5 | neu: `launcher.smartSearch` |

## 11. Phasen

1. Backend und Contract (erledigt: Commands, Mock, Tastenkürzel-Schalter).
2. Seiten App-Starter und Tastenkürzel, Kürzel umziehen, Galerie-Einträge.
3. Gruppe „Notizen und Fotos“ im App-Starter mit Miniaturen, Galerie-Einträge.
4. Vorausschau nach Bedarf.

## Abgleich mit der unabhängigen Prüfung (26.12.2026)

Ein frischer Agent bekam nur Bestand und Ziele. Übereinstimmend: eigene Seite App-Starter für die smarte Suche,
Emberwick-Einstellungen nur verlinken, Ergebnisse nur unterhalb der Apps, Kürzel raus aus „Position“, Zwischenablage
bleibt im Kontrollzentrum. Abweichungen und Entscheidung:

| Thema | Erster Entwurf | Prüfung | Entschieden |
|---|---|---|---|
| Tastenkürzel | Karte „Öffnen“ auf der Seite der Funktion | eigene Seite, eine Liste | Prüfung übernommen (Vorschlag), offene Frage 1 |
| Grenzen im App-Starter | 7 Apps + 3 Notizen + 3 Fotos | 3 + 2 + 2, insgesamt 7 | 4 Apps (fest ab Beginn der Eingabe) + 2 Notizen + 3 Fotos; die Grenze darf nicht erst beim Eintreffen der Ergebnisse sinken |
| Fehler im App-Starter | nur Log | eine Hinweiszeile pro Sitzung | Hinweiszeile, aber nur wenn Ordner freigegeben sind; ohne Freigabe kein Werben im App-Starter |
| Fotos | Miniaturreihe | Zeilen mit Miniatur als Icon | offene Frage 2 |
| Name | App-Starter | Starter (macht mehr als Apps) | offene Frage 3 |
| Quellen-Karte mit Apps/Befehle an/aus | – | vorgeschlagen | nicht gebaut (nicht gewünscht); Platz in §8 |

## Offene Fragen (für den Nutzer)

1. Tastenkürzel: eigene Seite „Tastenkürzel“ mit allen Kürzeln (Vorschlag), eine Karte „Tastenkürzel“ auf der
   Island-Seite, oder je auf der Seite der Funktion?
2. Fotos im App-Starter: Reihe aus Miniaturen (bildstark, ←/→ innerhalb der Reihe) oder Zeilen wie Notizen mit
   Miniatur als Icon (einheitlich, einfacher mit der Tastatur)?
3. Name: „App-Starter“ behalten (eingeführt) oder „Starter“, weil er jetzt auch Befehle, Notizen und Fotos findet?

## Stand

- Gebaut: Tastenkürzel-Schalter an ihrem bisherigen Ort (Island › Position), Backend der smarten Suche.
- Offen: Phasen 2–3, abhängig von den offenen Fragen.
