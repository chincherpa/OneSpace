# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

OneSpace: a Windows desktop app (Tauri 2, Rust backend + vanilla TypeScript frontend, no framework) that groups files/folders from anywhere on the PC into project "Spaces" **by reference only**. It stores paths and metadata, never moves, copies or deletes originals. UI text, error messages shown to users, and the README are in German.

## Commands

Requires Rust, Node 22, pnpm 10, WebView2, VS C++ Build Tools.

```powershell
pnpm install
pnpm tauri dev                                    # run app with hot reload (Vite on fixed port 1420)
pnpm build                                        # frontend only: tsc --noEmit + vite build (this is the TS type check)
pnpm tauri build                                  # installer → src-tauri\target\release\bundle\{nsis,msi}\
cargo test --manifest-path src-tauri/Cargo.toml   # all Rust tests
cargo test --manifest-path src-tauri/Cargo.toml normalize   # single test / name filter
```

There are no frontend tests and no linter config. CI (`.github/workflows/windows-build.yml`) runs `cargo test` then `pnpm tauri build` on every push and uploads the installer as artifact `OneSpace-windows`.

Version lives in three places and must be bumped together: `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`.

## Architecture

**Backend (`src-tauri/src/`)**
- `store.rs`: data model (`Data` → `Space` → `Item`), `Store` holding the current data file path. Writes are atomic (`*.json.tmp` + rename). `Settings` (custom data-file location) is a separate file in the app config dir so the data file itself can live on OneDrive/network shares. New fields on stored structs need `#[serde(default)]` to stay compatible with existing `spaces.json` files.
- `lib.rs`: all `#[tauri::command]`s, view models (`SpaceView`, `ItemView`, `SearchHit`…, serialized camelCase), and `run()` setup. State is `Mutex<Store>` plus `Config`. If the custom data location is unreadable at startup, it falls back to the default and surfaces a `startup_warning` rather than failing.
- `net.rs`: UNC / mapped network drive handling. `path_key` is the canonical identity for a path (case-insensitive; `Z:\a.pdf` == `\\server\share\a.pdf`), used for duplicate detection. `probe_all` stats paths grouped per share, in parallel threads, with per-share and total timeouts and a 30 s reachability cache, returning `ok` / `missing` / `offline`.
- `dragdrop.rs`: own OLE `IDropTarget` (Windows) registered on the WebView2 windows via `with_webview` in `run()`. wry's handler is disabled (`dragDropEnabled: false`) because it rejects drags without file paths. Accepts files (CF_HDROP / shell items) and browser links (`text/x-moz-url`, `UniformResourceLocatorW` + title from `FileGroupDescriptorW`, URL text) and emits `onespace://drag-drop` (`enter`/`over`/`drop`/`leave`, physical-pixel positions; `drop` carries `paths` or `links`). Never grants DROPEFFECT_MOVE.
- `links.rs`: pure helpers for web links. `Kind::Link` items store the http(s) URL in `path`; they are never probed (`space_health`, `probeVisible` skip them) and open via `open_url`, which only accepts http(s).
- `clipboard.rs`: Windows CF_HDROP file copy (with "Preferred DropEffect" = copy) and plain-text path copy; non-Windows stubs.

**Key backend rule:** view-building commands (`get_space`, `search`, `items_by_tag`…) work from the in-memory map only and never touch the file system. Anything that hits the disk (existence, size, mtime, opening, revealing, clipboard) goes through `async` commands wrapped in the `blocking()` helper (`spawn_blocking`) and through `net.rs` timeouts, so an offline network share can never freeze the UI. Keep it that way.

**Frontend (`src/`)**
- `api.ts`: typed `invoke` wrappers and TS mirrors of the Rust view models. Tauri maps camelCase JS args to snake_case Rust params.
- `main.ts`: the whole UI. Single global `state` object; `render()` rebuilds `#app` via HTML template strings (escape user data with `esc()`). Interaction is event delegation on `#app` keyed by `data-action` attributes in one big `switch`. File status comes asynchronously: `probeVisible()` calls `api.probe` and stores results in `state.probes`, then re-renders. Drag & drop (Explorer files and browser links) arrives via `listen("onespace://drag-drop")` from `dragdrop.rs`. UI-only preferences (theme, sidebar sort, grouping) live in `localStorage` under `onespace.*`; everything else is in the backend data file.
- `filetypes.ts`: extension → category mapping for "group by file type"; array order is display order.

**Adding a backend command** touches three places: the `#[tauri::command]` fn in `lib.rs`, the `generate_handler![...]` list in `run()`, and a wrapper (plus types) in `src/api.ts`.

Data file default: `%APPDATA%\com.onespace.app\spaces.json`.
