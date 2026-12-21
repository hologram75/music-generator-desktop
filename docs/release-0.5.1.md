# Music Generator 0.5.1 · CyberTek für Windows x64

Diese Version führt den Windows-Fork mit dem [Originalprojekt bis `bcca0c6`](https://github.com/rabbitfiremediacreation/music-generator-desktop/commit/bcca0c6) zusammen. Sie enthält CyberTek 0.5.0, die nachfolgenden Mastering-Verbesserungen und die ChatGPT-Integration des Forks.

## Neu seit dem Windows-Fork 0.3.1

- **CyberTek und Klangmeer.** In den Darstellungseinstellungen stehen neue animierte Szenen, Figuren und Farbpaletten zur Auswahl. Das Klangmeer visualisiert die zuletzt abgespielten Sekunden als Wellen.
- **Automatisches Mastering.** Vier Presets bearbeiten Klang, Stereobreite und Lautheit. Die Originalaufnahme bleibt in der Bibliothek erhalten. Im Mixer stehen ein Spektralfilter und ein Maximizer zur Verfügung.
- **Mehr Modelle unter Windows.** HeartMuLa, Stable Audio 3, MuLaCover, YuE2 und Text2midi sind über passende Enginepakete verfügbar. Der Modellmanager berücksichtigt Grafikspeicher und Plattform. ACE-Step bleibt die reguläre Windows-Engine. ACE Music v1 Flash ist in dieser Windows-Ausgabe deaktiviert.
- **Ideen aus Bildern und Audio.** Aus bis zu fünf Bildern kannst du zwei bearbeitbare Musikvorschläge erzeugen. Die Audioanalyse unterstützt unter anderem FLAC, M4A (AAC-LC und ALAC) sowie Ogg Vorbis.

## Mastering-Verbesserungen nach CyberTek 0.5.0

- **Kompression und EQ pro Spur.** Für getrennte Spuren kannst du Vorschläge berechnen, anhören und anpassen. [PR #532](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/532)
- **Genauere Lautheitsziele.** Der Maximizer sucht gezielter nach der gewünschten Lautheit und kontrolliert den Spitzenpegel der geschriebenen Datei. [PR #533](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/533)
- **De-Esser für getrennten Gesang.** Die starke Einstellung des Spektralfilters dämpft scharfe Zischlaute. Die Vorschau berücksichtigt die Anlaufzeit der beteiligten Kompressoren. [PR #534](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/534)

## MCP und ChatGPT

Unter **Einstellungen → MCP & Integrationen** bleiben lokaler MCP-Dienst und privater ChatGPT-Tunnel getrennt konfigurierbar. Der Tunnel nutzt weiterhin die expliziten Freigaben pro Werkzeug. Musik wird auf deinem Rechner berechnet. Für die Einrichtung und Freigaben siehe die [MCP-Anleitung](mcp.md#chatgpt-verbinden).

## Portables Windows-Paket

Das portable ZIP enthält die Windows-x64-Anwendung mit WebView2 und den benötigten Hilfsprogrammen. Die App bezieht die mit SHA-256 geprüften Enginepakete aus dem offiziellen CyberTek-Release 0.5.0. Unter **Einstellungen → Modelle → Engines** kannst du ein passendes Paket auch manuell als ZIP importieren.

Weitere Änderungen beschreibt das [CyberTek-Release des Originalprojekts](https://rabbitfiremediacreation.github.io/music-generator-desktop/de/releases/0-5-0/).
