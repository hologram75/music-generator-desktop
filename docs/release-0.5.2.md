# Music Generator 0.5.2 · MCP und ChatGPT für Windows x64

Mit 0.5.2 kannst du über MCP einen Master vorbereiten, ihn am PC anhören und anschließend rendern lassen. Der lokale MCP-Server bietet jetzt 46 Werkzeuge, mit **Update 2** fünfzig. Für den privaten ChatGPT-Tunnel kannst du 15 Werkzeuge einzeln freigeben.

## Drei neue Werkzeuge für beide Zugänge

- **Spuren vorbereiten.** `propose_master` schlägt Kompression und EQ für jede gespeicherte Mastering-Spur vor. Fehlen die Spuren, liefert die App `treatment: null`.
- **Vorher und nachher vergleichen.** `preview_master` öffnet den A/B-Vergleich in der Desktop-App. Du startest die Wiedergabe selbst und hörst Original und Bearbeitung bei angeglichener Lautheit. Die Audiodaten bleiben auf deinem Rechner.
- **CyberTek steuern.** `set_cybertek` aktiviert das Theme und speichert die gewünschten Einstellungen für Szene, Figur, Farben, Bewegung und Effekte. Mit `{"scene":"sea","sceneRotation":"off"}` bleibt das Klangmeer aktiv.

## Fünf weitere Freigaben für ChatGPT

- `master_song` startet das Mastering mit Preset, Lautheitsziel, Maximizer und optionalen Einstellungen je Spur. Bei getrenntem Gesang aktiviert der starke Spektralfilter den De-Esser. Ein erfolgreicher Durchlauf ersetzt den bisherigen Master derselben Qualitätsstufe.
- `select_song_version` wählt die Fassung für Wiedergabe und Export. Mit `remove_master` kannst du einen bestimmten Master dauerhaft entfernen. Das Original bleibt erhalten.
- `suggest_music_from_images` liefert direkt zwei Musikideen aus bis zu fünf JPEGs. Dafür muss das Bildmodell in der App eingerichtet sein. Bei Verwendung des ChatGPT-Tunnels laufen Bilder und Antworten über OpenAI.
- `rerender_song` berechnet eine andere Qualitätsstufe auf Plattformen mit ACE Music v1 Flash. Unter Windows ist Flash weiterhin deaktiviert.

Mit `get_song` kannst du die aktive Version, den Mastering-Status und Messwerte wie Lautheit und Spitzenpegel abrufen.

## Update und Freigaben

Entpacke das Windows-x64-ZIP vollständig in einen eigenen Ordner. Beende die bisherige App und starte **Music Generator.exe** aus dem neuen Ordner. Die App verwendet die geprüften Windows-Enginepakete aus CyberTek 0.5.0.

Die acht neuen Tunnelrechte sind standardmäßig aus. Wähle sie unter **Einstellungen → MCP & Integrationen → ChatGPT** aus, wende die Änderungen an und aktualisiere die Werkzeugliste in ChatGPT. Für Änderungen an Darstellung, Master und Songversionen verlangt der Tunnel nach deiner Zustimmung zusätzlich `confirm: true`.

## Update 2

Update 2 (Windows x64) bringt den Fork auf den Stand des Hauptprojekts bis [PR #582](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/582), der Vorbereitung von dessen 0.5.1. Aus dem Hauptprojekt kommen damit unter anderem: eigene Zielkurven und Stilrichtung mit Stilstärke fürs Mastering, Transienten und Tiefbass-Kontrolle, Lautheitsziele, die TikTok-Optimierung, der De-Esser auf getrenntem Gesang, DiT-Präzision und Low VRAM für die native Flash-Engine, die Labs-Experimente ACE Music v1 Flash auf Vulkan und acemusic.cpp, die Wahl der Quantisierung der Labs-Engines, der FP16-Schalter für ältere Grafikkarten und die Textgrenzen der Labs-Engines. Work-Ordner unterbrochener Songs räumt der nächste Start auf.

Im MCP-Server kommen vier Werkzeuge für eigene Zielkurven dazu: `list_master_curves`, `create_master_curve`, `rename_master_curve` und `delete_master_curve`. Der lokale Server bietet damit 50 Werkzeuge; der ChatGPT-Tunnel bleibt bei 15. `propose_master` schlägt nun auch Transienten vor; die Werkzeugliste in ChatGPT sollte nach dem Update neu geladen werden.

[MCP-Anleitung mit Beispielen](https://github.com/hologram75/music-generator-desktop/blob/v0.5.2/docs/mcp.md) · [Änderungen in 0.5.1](https://github.com/hologram75/music-generator-desktop/releases/tag/v0.5.1)
