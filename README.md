# Rust Explorer

A simple, lightweight desktop file manager built with Rust and Tauri 2,
React and TypeScript.

**Status:** v0.1 complete. See `RUST_EXPLORER_V0.1.md` for the plan.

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

## Features (v0.1)

- Browse directories, list files and folders with metadata
  (name, type, size, last modified)
- Navigate into folders, breadcrumbs and parent navigation
- Sidebar quick links (Home, Desktop, Documents, …)
- Open files with the system default application
- Loading, empty and filesystem error states
- Starts in the user's home directory

## Known limitations (v0.1)

- Read-only: no copy, move, rename or delete
- Breadcrumbs assume POSIX (`/`) paths — Windows paths are not supported
- Symlinks are followed one level only (never recursively)
- Opening files relies on the system opener (xdg-open on Linux)
- Sidebar quick links show an error if the folder does not exist

Out of scope for v0.1: copy/move/delete, search, tabs, previews,
bookmarks, storage analysis, Git integration, AI features.
