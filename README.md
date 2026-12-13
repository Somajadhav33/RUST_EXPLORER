# Rust Explorer

A simple, lightweight desktop file manager built with Rust and Tauri 2,
React and TypeScript.

**Status:** v0.4 complete. See `RUST_EXPLORER_V0.4.md` for the spec.

## Requirements

- [Rust](https://rustup.rs) (cargo)
- [Bun](https://bun.sh)
- Linux desktop dependencies for Tauri:
  `libwebkit2gtk-4.1-dev build-essential libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`

## Setup

```bash
bun install
```

## Run (development)

```bash
bun run tauri dev
```

## Build (release)

```bash
bun run tauri build
```

## Checks

```bash
cd src-tauri && cargo fmt --check && cargo check && cargo test
bun run build   # runs tsc + vite build
```

## Features

- Browse directories, list files and folders with metadata
  (name, type, size, last modified)
- File-type icons for folders, images, PDFs, documents, audio, video,
  archives and code
- Navigate into folders, breadcrumbs and parent navigation
- Sidebar quick links (Home, Desktop, Documents, …)
- Open files with the system default application
- Multi-selection: click, Ctrl-click, Shift-click ranges, Ctrl+A
- Copy, cut and paste files and folders (never overwrites — conflicts
  offer "Keep both" with automatic `name (1).ext` aliases)
- Rename (inline, F2) and delete (with confirmation, permanent)
- Keyboard shortcuts: Ctrl+A/C/X/V, F2, Delete, Escape
- Recursive filename search under the current directory (debounced,
  case-insensitive, partial match, result cap with partial-results notice)
- Sort by name, type, size or modified (ascending/descending, folders first)
- Filters: all/folders/files, file-type dropdown, show/hide hidden files
  (dotfiles hidden by default), clear/reset
- Multiple directory tabs (Ctrl+T new, Ctrl+W close, Ctrl+Tab switch)
  with independent directories and per-tab sort/filter/search state
- Bookmarked folders (sidebar, persists across restarts, unavailable
  paths marked)
- Recently visited directories (latest 20, most-recent-first, clearable,
  persistent)
- Loading, empty, in-progress, search and filesystem error states
- Starts in the user's home directory

## Known limitations

- Deletion is permanent — there is no trash or undo
- No overwrite option: existing destination items are never replaced
- Breadcrumbs assume POSIX (`/`) paths — Windows paths are not supported
- Symlinks are never followed recursively (copied/deleted as links)
- Opening files relies on the system opener (xdg-open on Linux)
- Sidebar quick links show an error if the folder does not exist
- Cross-filesystem moves use copy-then-delete (source kept until the
  copy succeeds)
- Search matches names only (no content search), stops at 500 results
  and reports unreadable folders as partial; no index or background
  scanning — a search runs per query
- Filter/hidden state resets when you navigate to another directory
- Bookmarks and history are stored per-user in the OS app-data
  directory (`bookmarks.json` / `recents.json`), never synchronized;
  failed writes keep the in-memory list until the next change
- Tab titles use the folder name; duplicate names are disambiguated
  with the parent directory

Out of scope: split panes, previews/thumbnails, bookmarks sync,
storage analysis, Git integration, AI features.
