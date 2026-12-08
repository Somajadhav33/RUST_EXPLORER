# Rust Explorer

A simple, lightweight desktop file manager built with Rust and Tauri 2,
React and TypeScript.

**Status:** v0.1 in progress. See `RUST_EXPLORER_V0.1.md` for the plan.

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
cd src-tauri && cargo fmt --check && cargo check
bun run build   # runs tsc + vite build
```

## Features (v0.1)

- Browse directories, list files and folders with metadata
- Navigate into folders, breadcrumbs and parent navigation
- Open files with the system default application
- Loading, empty and filesystem error states

Out of scope for v0.1: copy/move/delete, search, tabs, previews,
bookmarks, storage analysis, Git integration, AI features.
