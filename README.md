# OneSpace

Windows-Desktop-App (Tauri 2): Lege für jedes Projekt einen **Space** an und führe Dateien, Ordner und Ressourcen von überall auf dem PC zusammen, aus Dokumente, Downloads, OneDrive, Desktop oder anderen Projektordnern, **ohne die Originale zu verschieben oder zu kopieren**.

> Speichert die Karte, nicht die Dateien.

## Funktionen

- Spaces anlegen, umbenennen (Doppelklick in der Seitenleiste oder Titel im Space), einfärben (Klick auf den Farbpunkt: Palette oder eigene Farbe), löschen. Beim Löschen werden nur die Verknüpfungen entfernt, nie Dateien.
- Spaces in der Seitenleiste sortieren: alt zuerst, neu zuerst oder nach Name.
- Dateien/Ordner per **Drag & Drop aus dem Explorer** hinzufügen. Wer auf einen Space in der Seitenleiste zieht, fügt die Elemente direkt dort hinzu. Alternativ geht es über die Dateiauswahl.
- **Weblinks aus dem Browser:** Einen Link auf einer Webseite, die Adresse aus der Adressleiste (bzw. das Schloss-Symbol davor) oder einen Tab in einen Space ziehen. Gespeichert wird nur die URL, der Seitentitel wird, wenn der Browser ihn mitliefert, als Bezeichnung übernommen (Chrome, Edge, Firefox). Ein Klick auf „Im Browser öffnen“ oder ein Doppelklick öffnet die Seite im Standardbrowser. Links haben dieselben Funktionen wie Dateien: Bezeichnung, Notiz, Tags, Suche, Filter. Statt „Pfad kopieren“ wird der Link kopiert; Strg+C kopiert Links als Text. Erlaubt sind nur `http://`- und `https://`-Adressen, und es wird nichts aus dem Internet geladen.
- Jede Verknüpfung zeigt ihren Herkunftsort (Dokumente, Downloads, OneDrive …), Größe und Änderungsdatum.
- Elemente öffnen (Doppelklick) oder im Explorer anzeigen. Weblinks öffnen sich im Browser.
- **In die Zwischenablage kopieren:** einzeln über das Kopier-Symbol oder per Mehrfachauswahl (Klick, Strg+Klick, Umschalt+Klick, Strg+A) und **Strg+C**. Kopiert werden die echten Dateien/Ordner, wie im Explorer. Mit Strg+V lassen sie sich im Explorer, in Outlook, Teams usw. einfügen, in Texteditoren als Pfade. **Strg+Umschalt+C** bzw. „Pfade kopieren“ kopiert nur die Pfade als Text. Jedes Element hat dafür zusätzlich ein eigenes Symbol „Pfad kopieren“ (auch bei nicht gefundenen Dateien und in den Suchtreffern).
- Eigene Bezeichnung und Notiz pro Element, zum Beispiel welche Rolle es im Projekt spielt.
- **Tags:** Jedes Element kann beliebig viele Schlagwörter bekommen (Stift-Symbol, kommagetrennt; vorhandene Tags lassen sich per Klick übernehmen). Groß-/Kleinschreibung spielt keine Rolle, `#rechnung` und `Rechnung` sind dasselbe Tag.
- **Dashboard** (Startseite): listet alle Tags mit Anzahl. Ein Klick auf ein Tag zeigt alle Elemente damit, über alle Spaces hinweg, mit denselben Aktionen wie im Space (öffnen, kopieren, im Explorer zeigen, Pfad kopieren, bearbeiten, entfernen, Mehrfachauswahl, Filter, Sortierung) und einem Link zum jeweiligen Space. Tags an einem Element sind ebenfalls anklickbar und führen dorthin.
- Erkennung verschobener oder gelöschter Originale („Nicht gefunden“) und **Neu verknüpfen**.
- **Netzwerkordner:** UNC-Pfade (`\\server\freigabe\…`) und verbundene Netzlaufwerke (`Z:\…`) werden erkannt und als „Netzwerk · server\freigabe“ angezeigt. `Z:\a.pdf` und `\\server\freigabe\a.pdf` gelten als dieselbe Datei.
- Ist eine Freigabe nicht erreichbar (VPN aus, NAS im Ruhezustand), zeigt die App **„Offline“** statt „Nicht gefunden“ und friert nicht ein. Alle Dateisystem-Prüfungen laufen im Hintergrund, mit 2 s Timeout pro Freigabe. Das Ergebnis wird 30 s zwischengespeichert.
- Filtern/Sortieren innerhalb eines Space, Suche über alle Spaces („In welchem Projekt war diese Datei?“). Beides berücksichtigt auch Tags.
- **Nach Dateiart gruppieren:** Ein Schalter in der Werkzeugleiste ordnet die Elemente automatisch in Gruppen ein: Ordner, Weblinks, Dokumente (inkl. PDF, Tabellen und Präsentationen), Bilder & Grafiken, Videos, Audio, E-Mails, Archive, Code & Daten, Programme & Verknüpfungen, Sonstige. Gruppen lassen sich einzeln oder alle auf einmal auf- und zuklappen und komplett auswählen. Filter und Sortierung gelten innerhalb der Gruppen. Die Zuordnung der Dateiendungen steht in `src/filetypes.ts`.
- Doppelte Pfade werden erkannt, unter Windows ohne Beachtung der Groß-/Kleinschreibung.
- Helles und dunkles Design: Umschalter oben in der Seitenleiste, in den Settings auch „Wie Windows“.

## Datenhaltung

Alle Spaces liegen als JSON standardmäßig in `%APPDATA%\com.onespace.app\spaces.json`. Gespeichert werden nur Pfade und Metadaten. Das Schreiben ist atomar (temporäre Datei + Rename).

Unter **Settings → Speicherort der Daten** lässt sich ein anderer Ordner wählen (z. B. OneDrive oder ein Netzlaufwerk). Die bisherige Datei bleibt dabei liegen. Liegt am Ziel schon eine `spaces.json`, kann sie übernommen oder überschrieben werden (vorher als `spaces.json.bak` gesichert). Der gewählte Ort steht in `%APPDATA%\com.onespace.app\settings.json`. Ist er beim Start nicht erreichbar, startet die App mit dem Standardort und zeigt einen Hinweis.

Design und Sortierung der Seitenleiste sind reine AnsichtsSettings und werden im WebView gespeichert.

## Entwicklung (Windows)

Voraussetzungen: [Rust](https://rustup.rs), Node 22, pnpm, WebView2 (in Windows 10/11 enthalten), Visual Studio Build Tools (C++).

```powershell
pnpm install
pnpm tauri dev      # App mit Hot-Reload starten
pnpm tauri build    # Installer (.exe/.msi) unter src-tauri\target\release\bundle\
cargo test --manifest-path src-tauri/Cargo.toml
```

Ohne lokale Toolchain baut der GitHub-Workflow **Windows build** bei jedem Push den Installer. Er liegt dann unter *Actions → Lauf → Artifacts → OneSpace-windows*.

## Aufbau

| Pfad | Inhalt |
| --- | --- |
| `src-tauri/src/store.rs` | Datenmodell (Space, Item), Laden/Speichern |
| `src-tauri/src/net.rs` | UNC/Netzlaufwerke, Dateisystem-Prüfung mit Timeout |
| `src-tauri/src/lib.rs` | Tauri-Commands: CRUD, Suche, Tags, Öffnen/Explorer, Herkunftsort |
| `src-tauri/src/dragdrop.rs` | Eigenes Drag & Drop (Windows): Dateien aus dem Explorer und Links aus dem Browser |
| `src-tauri/src/links.rs` | Weblinks: Prüfung (nur http/https), Anzeige, Auswertung der Browser-Formate |
| `src/api.ts` | Typisierte Wrapper um `invoke` |
| `src/main.ts` | UI (Vanilla TS), Drag & Drop, Dialoge |
| `src/filetypes.ts` | Dateiart-Kategorien für die Gruppierung |
| `src/styles.css` | Styles inkl. Dark Mode |
