# Rust Explorer

A simple, lightweight desktop file manager built with Rust and Tauri 2,
React and TypeScript.

**Status:** v0.3 complete. See `RUST_EXPLORER_V0.3.md` for the spec.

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

Out of scope: tabs, previews/thumbnails, bookmarks, storage analysis,
Git integration, AI features.
