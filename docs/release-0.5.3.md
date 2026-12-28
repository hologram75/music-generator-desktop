# Music Generator 0.5.3 · Upstream 0.5.1 mit MCP und ChatGPT für Windows x64

0.5.3 steht auf dem Stand von Upstream-`main` (`294e6f7`, CyberTek 0.5.1) und enthält alle Funktionen des Hauptprojekts. Der lokale MCP-Server bietet 53 Werkzeuge, drei davon erst mit eingeschaltetem Labs-Schalter. Für den privaten ChatGPT-Tunnel bleiben 15 Werkzeuge einzeln freigebbar.

## Aus dem Hauptprojekt neu seit 0.5.2 Update 2

- **Live-Mastering:** Bearbeitungen hören, während der Song läuft, über den ganzen Song oder in einer Schleife von 20 Sekunden, mit Umschalten zwischen Original und Master bei angeglichener Lautheit. Unter Labs kann ein eigener VST3-Effekt vor Lautstärke und Limiter liegen, auch unter Windows x64. (#650, #601, #602, #625)
- **Easy-Ansicht:** Der Schalter **Easy | Erweitert** in der Titelleiste blendet ein, was du für einen Song nicht brauchst. Bis zu zehn Versionen auf einmal. Neue Installationen starten in Easy, bei einem Update bleibst du in Erweitert. (#599, #650)
- **Problem melden:** Eine Einstellungsseite kopiert eine Vorlage mit App-Version, Rechner, Einstellungen und letzten Fehlern für ein GitHub-Issue. Die App sendet nichts. Unter Labs schaltet **Debug-Funktionen für MCP** drei Werkzeuge für Coding-Agents frei: `get_debug_report`, `read_debug_log` und `draft_issue`.
- **Bibliothek:** Mehrere Songs auswählen und gemeinsam löschen (#618). Getrennte Spuren und Flash-Zwischenergebnisse in einen eigenen Ordner verschieben, auch auf ein anderes Laufwerk (#586).
- **Mixer und Export:** Gesangsspuren mit **DETUNE** bis zu einem Halbton verstimmen (#596). Exporte tragen Songtitel und Versionsbuchstaben im Dateinamen (#597).
- **Modelle und LoRA:** Einstellungen erklären Zweck und Empfehlung jedes Modelltyps (#623). Eigene LoRAs für ACE-Step und Stable Audio 3 vom eigenen Rechner hinzufügen (#583). Unter Labs: LoRA-Training mit eigenen Aufnahmen und für ACE-Step 1.5 XL-SFT auf dem Mac (#583, #584).
- **Flash-Partitur:** MIDI-Export mit Instrumenten je Spur (#622). Akkordblatt mit Songtext unter Labs (#624).
- **Kleinere Änderungen:** AIFF-Dateien in der Audioanalyse (#620), Einstellungsdialog wächst mit dem Fenster (#619), Startargumente von ACE-Step im Engine-Log (#617), Startassistent empfiehlt den NVIDIA-Treiber nur ohne vorhandenen Treiber (#587, #611), PDF-Pakete mit Lizenztexten (#645).

**Behoben:** YuE2 unter Windows scheitert nicht mehr daran, dass die Engine ihre Request-Datei nicht lesen kann (#648). ACE-Step stürzt mit einem LoRA in `Q4_K_M`, `Q5_K_M` und `Q6_K` nicht mehr ab (#600, #605); die App empfiehlt dann `Q8_0` oder `BF16`, weil ein LoRA in diesen Formaten weniger wirkt (#604). Linux nutzt bei der Spurtrennung die Bibliotheken des Systems (#649).

Angaben des Hauptprojekts zu 0.5.1, was unter Windows noch nicht geprüft ist: Live-Mastering nach Gehör, der YuE2-Fix mit einem echten YuE2-Song, der VST3-Effekt außerhalb automatisierter Tests und der Download der CUDA-Laufzeit in Easy mit einer echten NVIDIA-Karte. Details stehen in den [Versionshinweisen von 0.5.1](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.5.1).

## MCP und ChatGPT in diesem Fork

- **Unverändert:** die Verbindung über den privaten OpenAI-Tunnel, die 15 einzeln freigebbaren Werkzeuge und die `confirm: true`-Pflicht für Änderungen. Gespeicherte Tunnel-ID, Schlüssel und Rechte bleiben gültig.
- **A/B-Vorschau:** `preview_master` öffnet den Hörvergleich wie bisher, und du startest die Wiedergabe selbst. Die Vorschau nutzt jetzt die Mastering-Vorschau des Hauptprojekts. Live-Monitoring und VST3-Effekte bleiben im lokalen Player; dieser Dialog speichert keinen Master.
- **Lokaler MCP-Dienst:** 53 Werkzeuge (35 und 18 für Stems). Neu sind die drei Debug-Werkzeuge hinter dem Labs-Schalter.
- **ChatGPT-Tunnel:** weiterhin 15 Werkzeuge. Die Debug-Werkzeuge lesen Logs und Problemberichte und bleiben dort gesperrt.

Einrichtung und Werkzeugliste: [MCP-Anleitung](mcp.md).

## Update

- Die bisherige App schließen, das ZIP vollständig in einen neuen Ordner entpacken und **Music Generator.exe** starten. Die kompakte Ausgabe benötigt die installierte Microsoft Edge WebView2 Runtime.
- Die Update-Prüfung der App bietet diese Version auch von selbst an: Sie fragt `releases/latest` von [hologram75/music-generator-desktop](https://github.com/hologram75/music-generator-desktop/releases) ab. Vorschaukanäle wie im Hauptprojekt gibt es im Fork nicht.
- Die Engine-Pakete dieses Builds liegen im selben Release. Die App installiert und aktualisiert Engines von dort.
- Beim ersten Start kommen acht Tabellen für das LoRA-Training dazu, in vier Migrationsschritten. Sichere die Bibliothek vor dem Update: 0.5.2 öffnet eine Bibliothek mit diesem Datenbankstand nicht mehr.
- **Problem melden** führt wie im Hauptprojekt zu dessen Issue-Tracker.

[Änderungen in 0.5.2](https://github.com/hologram75/music-generator-desktop/releases/tag/v0.5.2)
