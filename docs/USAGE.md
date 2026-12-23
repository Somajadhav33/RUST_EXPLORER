# Rust Explorer — User Guide

A lightweight desktop file manager for Linux, built with Rust (Tauri 2)
and React. This guide covers everyday use. Build and development
instructions are in the [README](../README.md).

## Getting started

Start the app with `bun run tauri dev`, or install one of the release
bundles from `src-tauri/target/release/bundle/` (`.deb`, `.rpm`,
`.AppImage`, pacman `tar.gz`). It opens in your home directory.

## Navigating

- **Sidebar — Places**: quick links to Home, Desktop, Documents,
  Downloads, Pictures, Music, Videos. Click to jump there.
- **Breadcrumbs**: shows the current path. Click any segment to jump
  to that folder; the `↑` button goes to the parent folder.
- **Tabs**: each tab keeps its own directory, selection, sort, filter
  and search state. `Ctrl+T` opens a new tab, `Ctrl+W` closes one,
  `Ctrl+Tab` switches. Duplicate folder names are disambiguated with
  the parent directory.
- **Bookmarks**: the `+` next to the *Bookmarks* heading bookmarks the
  current folder; the `×` on an entry removes it. Bookmarks persist
  across restarts; unavailable paths are marked.
- **Recent**: the last 20 visited folders, most recent first. *Clear*
  empties the list. Also persists across restarts.

## Working with files

- **Select**: click a row. `Ctrl`-click toggles, `Shift`-click selects
  a range, `Ctrl+A` selects everything. `Esc` clears the selection.
- **Open**: double-click a folder to enter it; double-click a file to
  open it with the system default application.
- **Copy / Cut / Paste**: toolbar buttons or `Ctrl+C` / `Ctrl+X` /
  `Ctrl+V`. Existing destination items are never overwritten — a
  conflict dialog offers *Keep both* (auto-aliases `name (1).ext`),
  *Skip*, or *Cancel*.
- **Rename**: `F2` or the toolbar button; edit inline, `Enter`
  confirms, `Esc` cancels.
- **Delete**: `Delete` or the toolbar button, with confirmation.
  Deletion is **permanent** — there is no trash or undo.

## Search, sorting, filtering

- **Search**: type in the search box to recursively match filenames
  under the current directory (debounced, case-insensitive, partial
  match, capped at 500 results with a partial-results notice). `Esc`
  or the `×` clears it. Unreadable folders are reported as partial.
- **Sort**: click a column header (Name, Type, Size, Modified) to sort
  ascending/descending; folders always come first.
- **Filter**: *All* / *Folders* / *Files*, a file-type dropdown, a
  *Hidden* toggle (dotfiles are hidden by default), and *Reset* to
  clear all filters. Filter and hidden state reset when you navigate
  to another directory.

## Developer Mode

The sidebar's *Developer* section shows, for the current directory:

- Repository root, branch (or detached HEAD), and clean/dirty state
  with staged / modified / untracked counts.
- Detected project types (Rust, Node.js, Bun, React, Next.js, Python,
  Go, Maven, Gradle, .NET) as labels.
- **Open Terminal** / **Open Editor**: launches the system terminal or
  the first editor found on `PATH` (VSCodium, VS Code, Cursor, Zed,
  Sublime Text, or generic `editor`). If none is installed, a clear
  error is shown — there is no silent fallback.
- The refresh button re-reads `git status` (read-only — the app never
  modifies a repository).

## Storage Intelligence

Click **Analyze storage…** in the sidebar to open the storage panel
for the current folder:

- **Analyze Storage**: apparent-size totals, per-category usage
  (images / video / audio / documents / archives / code / apps) and a
  top-level folder breakdown, with live progress. Cancel at any time —
  partial results are labelled as such.
- **Large Files**: everything above the size threshold (default
  100 MB, adjustable in the panel), sortable, capped at 500 matches.
- **Find Duplicates**: exact byte-identical files grouped by size,
  then verified with SHA-256. Each group shows copy count, size and
  redundant bytes. Files that change mid-scan drop out of the report.
- **Reveal** on any result navigates to the folder containing that
  file.

Sizes are apparent sizes (no block-allocation rounding). Scans are
one-shot — there is no background or scheduled re-scanning.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close tab |
| `Ctrl+Tab` | Next tab |
| `Ctrl+A` | Select all |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copy / cut / paste |
| `F2` | Rename (single selection) |
| `Delete` | Delete selected (with confirmation) |
| `Esc` | Clear selection, cancel rename, or clear search |
| `Enter` | Confirm rename / open focused item |

## Notes and limitations

See **Known limitations** in the [README](../README.md) — permanent
deletion, no overwrite, POSIX paths only, symlink handling, search
caps, and per-user (non-synchronized) bookmark storage.
