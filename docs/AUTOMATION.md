# Automationen

rice entscheidet nicht selbst, *wann* etwas passieren soll. Das übernimmt ein anderes Programm (AutoHotkey, die
Windows-Aufgabenplanung, ein Stream Deck …) und ruft dann eine **Aktion** in rice auf:

```
rice.exe --action pomodoro.start
```

So bleiben die Regeln („im Büro-WLAN Pomodoro starten“) außerhalb von rice, und rice muss nur wissen, wie es eine
Aktion ausführt.

## Aktionen

| Aktion | Wirkung | „Nichts zu tun“, wenn … |
|---|---|---|
| `pomodoro.start` | Startet einen Pomodoro (Fokus). | schon einer läuft, pausiert ist oder auf den Start der nächsten Phase wartet |
| `pomodoro.pause` | Pausiert die laufende Phase. | nichts läuft |
| `pomodoro.resume` | Setzt eine pausierte Phase fort oder startet die wartende. | nichts pausiert ist oder wartet |
| `pomodoro.skip` | Beendet die Phase und startet die nächste. | kein Pomodoro läuft |
| `pomodoro.stop` | Beendet den Pomodoro. | kein Pomodoro läuft |
| `pomodoro.toggle` | Eine Taste für alles: starten, pausieren, fortsetzen oder die wartende Phase starten. | – |
| `timer.start <Minuten>` | Startet einen Timer, z. B. `rice.exe --action timer.start 10` (1–1440 Minuten). | – |
| `media.toggle` | Musik abspielen oder pausieren. | keine App Musik anbietet |
| `media.next` / `media.previous` | Nächster bzw. vorheriger Titel. | keine App Musik anbietet |
| `island.toggle` | Öffnet oder schließt das Kontrollzentrum. | – |
| `launcher.toggle` | Öffnet oder schließt den App-Starter. | – |

Neue Aktionen kommen in `RiceAction` (`web/src/backend/contract.ts` und `crates/rice-core/src/contract.rs`, ein Test
hält beide gleich) und in `web/src/island/actions.ts`.

## Exit-Codes

| Code | Bedeutung | Was tun |
|---|---|---|
| `0` | Ausgeführt, oder es war nichts zu tun | – |
| `1` | rice läuft nicht oder ist noch nicht bereit (z. B. direkt nach der Anmeldung) | später noch einmal versuchen |
| `2` | Unbekannte Aktion oder falsche Minuten (fehlen, keine Zahl, außerhalb 1–1440, oder bei einer Aktion ohne Minuten angegeben) | Schreibweise prüfen |

rice.exe hat kein Konsolenfenster. PowerShell wartet deshalb nicht von selbst auf das Ende und zeigt nichts an. Zum
Ausprobieren:

```powershell
(Start-Process "$env:LOCALAPPDATA\rice\rice.exe" '--action pomodoro.start' -Wait -PassThru).ExitCode
```

(`%LOCALAPPDATA%\rice` ist der Standardordner des Installers.) Wer die Ausgabe sehen will, leitet sie um:
`rice.exe --action pomodoro.start | Out-String`.

## Sicherheit

- Der Aufruf geht über eine Named Pipe (`\\.\pipe\rice-actions-<Sitzung>`, Entwicklung mit Suffix `-dev`), die nur der
  angemeldete Benutzer öffnen kann; Zugriffe aus dem Netz werden abgelehnt.
- `rice.exe --action` spricht nur mit einem rice, das **dieselbe `rice.exe`** ist. Ein Skript sollte deshalb den Pfad
  des laufenden rice verwenden (das AutoHotkey-Skript macht das von selbst).
- Aktionen steuern nur rice selbst (Pomodoro, Timer, Musik, Kontrollzentrum), sie starten keine Programme und lesen
  nichts aus.

## Beispiel: Pomodoro im WLAN starten (AutoHotkey)

`automation/wlan-pomodoro.ahk` (AutoHotkey v2) startet einen Pomodoro, sobald der Rechner mit einem der eingetragenen
WLANs verbunden ist – aber nur, wenn noch keiner läuft.

1. Oben im Skript die WLAN-Namen eintragen, genau wie Windows sie anzeigt (Groß-/Kleinschreibung zählt):
   ```autohotkey
   WIFI_NAMES := ["Büro", "Bibliothek"]
   ```
2. Doppelklick auf das Skript startet es (Symbol im Infobereich).
3. Damit es bei jeder Anmeldung läuft: Win+R → `shell:startup` → eine Verknüpfung zum Skript in diesen Ordner legen.

Verhalten:

- Das Skript schaut alle 10 Sekunden nach dem WLAN (`CHECK_SECONDS`). Es liest die echte SSID über die
  WLAN-Schnittstelle von Windows. Der Netzwerkname in den Windows-Einstellungen kann davon abweichen (z. B. „Büro 2“).
- Als „angekommen“ gilt: verbunden mit einem eingetragenen WLAN, das mindestens 10 Minuten nicht da war
  (`AWAY_MINUTES`). Das ist beim Skriptstart so, beim Ankommen im Büro und nach längerem Standby. Ein kurzer
  WLAN-Aussetzer startet also keinen Pomodoro neu, den du selbst beendet hast.
- Läuft rice noch nicht (direkt nach der Anmeldung), versucht das Skript es bis zu drei Minuten lang erneut.
- Verlangt Windows für den WLAN-Namen die Standortfreigabe, meldet sich das Skript einmal. Dann unter
  Einstellungen → Datenschutz und Sicherheit → Standort den Zugriff für Desktop-Apps erlauben.

## Andere Auslöser

Jedes Programm, das ein Programm mit Argumenten starten kann, funktioniert genauso:

- **Aufgabenplanung:** Aufgabe mit dem Trigger „Bei einem Ereignis“ (z. B. Protokoll
  `Microsoft-Windows-WLAN-AutoConfig/Operational`, Ereignis 8001 = WLAN verbunden; die SSID steht im Feld `SSID`) und
  der Aktion `rice.exe --action pomodoro.start`.
- **Stream Deck, PowerToys, Launcher:** eine Taste oder ein Befehl, der `rice.exe --action …` startet.
- **Tastenkürzel mit AutoHotkey:** z. B. `#!p::Run('"C:\…\rice.exe" --action pomodoro.toggle', , "Hide")` legt den
  Pomodoro auf Win+Alt+P (den Pfad zur `rice.exe` einsetzen).
