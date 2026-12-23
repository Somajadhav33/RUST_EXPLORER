# Rust Explorer

A simple, lightweight desktop file manager built with Rust and Tauri 2,
React and TypeScript.

**Status:** v0.7 complete. See `RUST_EXPLORER_V0.7.md` for the spec.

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

## Install

`bun run tauri build` produces four packages in
`src-tauri/target/release/bundle/`. Install one of them (the app
launches as **Rust Explorer** from your app menu, or run `tauri-app`):

**Debian / Ubuntu**

```bash
sudo apt install "./src-tauri/target/release/bundle/deb/Rust Explorer_0.1.0_amd64.deb"
```

**Fedora**

```bash
sudo rpm -i "src-tauri/target/release/bundle/rpm/Rust Explorer-0.1.0-1.x86_64.rpm"
```

**Arch (pacman — uses the shipped PKGBUILD)**

```bash
mkdir -p pkg && cd pkg
cp "../src-tauri/target/release/bundle/pacman/PKGBUILD" \
   "../src-tauri/target/release/bundle/pacman/Rust Explorer_0.1.0_x86_64.tar.gz" .
makepkg -si
```

**Any distro (AppImage — no install)**

```bash
chmod +x "src-tauri/target/release/bundle/appimage/Rust Explorer_0.1.0_amd64.AppImage"
"src-tauri/target/release/bundle/appimage/Rust Explorer_0.1.0_amd64.AppImage"
```

Runtime dependency on all paths: `webkit2gtk-4.1` (usually already
present on desktop Linux).

## Checks

```bash
cd src-tauri && cargo fmt --check && cargo check && cargo test
bun run build   # runs tsc + vite build
```

## Design (v0.7)

Rust Explorer uses a "Glass + Neo" visual system — flat foundations with
restrained glass and neumorphic accents:

- **Tokens** (`src/styles/tokens.css`): one colour palette, spacing
  scale, radii, type scale, glass and neumorphic variables. All colours
  are defined there — no hard-coded hex elsewhere.
- **Base** (`src/styles/base.css`): element defaults, one global
  `:focus-visible` ring, control transitions, `prefers-reduced-motion`
  support.
- **Shared primitives** (`src/styles/components.css`): `.btn` /
  `.btn-primary` / `.btn-danger`, `.badge` — one button family for
  toolbars, panels, and dialogs.
- **Glass**: translucent white surfaces with blur on the app header and
  sidebar only, with a solid fallback when backdrop blur is unsupported.
- **Neumorphism**: pressed-in shadows on small controls (active filter
  buttons, primary buttons), never on cards or file rows.
- **Flat**: the file list and data-heavy views stay flat; selection uses
  a soft accent tint and a left accent bar, never heavy shadows.

## Usage

See [docs/USAGE.md](docs/USAGE.md) for the full user guide:
navigation, file operations, search and filters, tabs and bookmarks,
Developer Mode, Storage Intelligence, and keyboard shortcuts.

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
- Developer panel (sidebar): repository root, branch or detached HEAD,
  clean/dirty state with staged/modified/untracked counts, and
  project-type labels (Rust, Node.js, Bun, React, Next.js, Python, Go,
  Maven, Gradle, .NET) — refreshed on navigation with a manual refresh
- Open the current directory in the system terminal or an external
  editor (VSCodium, VS Code, Cursor, Zed, Sublime Text, generic
  `editor`; clear error when none is installed — no silent fallback)
- Storage panel: analyze the current folder for apparent-size totals,
  per-category usage (images/video/audio/documents/archives/code/apps)
  and top-level folder breakdown, with live scan progress, cancel and
  partial-result labels
- Large files by a size threshold (default 100 MB, sortable, capped at
  500 matches) and exact-duplicate detection (size groups, then
  SHA-256 byte comparison, redundant bytes per group)
- Loading, empty, in-progress, search and filesystem error states
- Starts in the user's home directory

## Known limitations

- Deletion is permanent — there is no trash or undo
- No overwrite option: existing destination items are never replaced
- Breadcrumbs assume POSIX (`/`) paths — Windows paths are not supported
- Symlinks are never followed recursively (copied/deleted as links);
  storage scans count them as neither files nor folders and never
  traverse them, so a link target's size is not included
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
- Developer panel covers the current directory only: detection reads
  marker files and runs read-only `git status` (never modifies a
  repository), with no parent-directory project detection beyond the
  repository-root walk
- Terminal and editor discovery walk a fixed candidate list on `PATH`;
  apps under other names must be symlinked to a known candidate
- Storage sizes are apparent sizes (no block-allocation rounding);
  large-file results cap at 500 matches, duplicate hashing re-checks
  size/mtime so files changing mid-scan drop out of the report, and
  scans are one-shot (no background or scheduled re-scanning)

Out of scope: split panes, previews/thumbnails, bookmarks sync,
full Git client (commits, branches, diffs), AI features.
