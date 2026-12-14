import { useCallback, useEffect, useState } from "react";
import { AppShell } from "./components/layout/AppShell";
import { EmptyDirectory } from "./features/explorer/components/EmptyDirectory";
import { FileList } from "./features/explorer/components/FileList";
import { applyFilter, DEFAULT_FILTER, extensionsOf } from "./features/explorer/filter";
import { FilterBar } from "./features/explorer/components/FilterBar";
import { nextSort, sortEntries } from "./features/explorer/sort";
import {
  getHomeDirectory,
  listDirectory,
  openFile,
  searchDirectory,
} from "./features/explorer/services/explorer";
import type { FileEntry } from "./features/explorer/types/file";
import { TabStrip } from "./features/tabs/components/TabStrip";
import { makeTab, type TabState } from "./features/tabs/types/tab";
import { useBookmarks } from "./features/bookmarks/hooks/useBookmarks";
import { useRecents } from "./features/recent-locations/hooks/useRecents";
import { ConflictBar, DeleteBar, Toolbar } from "./features/file-operations/components/Toolbar";
import { useFileOperations } from "./features/file-operations/hooks/useFileOperations";
import { StoragePanel } from "./features/storage/components/StoragePanel";
import "./App.css";

function App() {
  const [home, setHome] = useState("");
  const [bootError, setBootError] = useState("");
  const [tabs, setTabs] = useState<TabState[]>([]);
  const [activeId, setActiveId] = useState("");
  const [openError, setOpenError] = useState("");
  const [storageOpen, setStorageOpen] = useState(false);
  const bookmarks = useBookmarks();
  const recents = useRecents();

  const active = tabs.find((t) => t.id === activeId);

  // every async write is tagged with its tab id, so a late response can
  // never land in a different tab
  const updateTab = useCallback(
    (id: string, patch: Partial<TabState> | ((t: TabState) => Partial<TabState>)) => {
      setTabs((ts) =>
        ts.map((t) => (t.id === id ? { ...t, ...(typeof patch === "function" ? patch(t) : patch) } : t)),
      );
    },
    [],
  );

  const load = useCallback(
    (id: string, target: string) => {
      updateTab(id, { status: "loading" });
      listDirectory(target)
        .then((list) =>
          updateTab(id, (t) => ({
            path: target,
            entries: list,
            status: "ok",
            error: "",
            selected: new Set(),
            // v0.3 behavior: filters reset when the directory changes,
            // but survive tab switches and in-tab reloads
            ...(t.path === target ? {} : { filter: DEFAULT_FILTER }),
          })),
        )
        .catch((e) => updateTab(id, { status: "error", error: String(e) }));
    },
    [updateTab],
  );

  useEffect(() => {
    getHomeDirectory()
      .then((h) => {
        setHome(h);
        const tab = makeTab(h);
        setTabs([tab]);
        setActiveId(tab.id);
        load(tab.id, h);
      })
      .catch((e) => setBootError(String(e)));
  }, [load]);

  const ops = useFileOperations({
    destPath: active?.path ?? "",
    selected: active ? [...active.selected] : [],
    reload: () => {
      if (!active) return;
      load(active.id, active.path);
      updateTab(active.id, (t) => ({ searchEpoch: t.searchEpoch + 1 }));
    },
  });

  // a fresh directory invalidates open-error feedback
  useEffect(() => {
    setOpenError("");
  }, [activeId, active?.path]);

  // debounce the active tab's search input
  useEffect(() => {
    if (!active) return;
    const id = active.id;
    const q = active.query.trim();
    if (!q) {
      if (active.appliedQuery !== "") updateTab(id, { appliedQuery: "" });
      return;
    }
    const t = setTimeout(() => updateTab(id, { appliedQuery: q }), 250);
    return () => clearTimeout(t);
    // primitive deps: other updates to `active` (selection clicks) must
    // not restart the debounce
  }, [active?.id, active?.query, updateTab]);

  // run the active tab's search; the cleanup flag stops superseded
  // responses from landing, and updateTab(id) keeps responses out of
  // other tabs entirely
  useEffect(() => {
    if (!active) return;
    const id = active.id;
    if (!active.appliedQuery) {
      updateTab(id, (t) =>
        t.search.state === "idle" ? {} : { search: { state: "idle", result: null, error: "" } },
      );
      return;
    }
    let stale = false;
    updateTab(id, { search: { state: "searching", result: null, error: "" } });
    searchDirectory(active.path, active.appliedQuery)
      .then((result) => {
        if (!stale) updateTab(id, { search: { state: "done", result, error: "" } });
      })
      .catch((e) => {
        if (!stale) updateTab(id, { search: { state: "error", result: null, error: String(e) } });
      });
    return () => {
      stale = true;
    };
  }, [active?.id, active?.path, active?.appliedQuery, active?.searchEpoch, updateTab]);

  function newTab() {
    if (!home) return;
    const tab = makeTab(home);
    setTabs((ts) => [...ts, tab]);
    setActiveId(tab.id);
    load(tab.id, home);
  }

  function closeTab(id: string) {
    if (tabs.length === 1) {
      const tab = makeTab(home);
      setTabs([tab]);
      setActiveId(tab.id);
      load(tab.id, home);
      return;
    }
    const index = tabs.findIndex((t) => t.id === id);
    const next = tabs.filter((t) => t.id !== id);
    setTabs(next);
    if (id === activeId) {
      setActiveId(next[Math.min(index, next.length - 1)].id);
    }
  }

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      const target = e.target as HTMLElement;
      if (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable)
        return;

      const mod = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();

      if (mod && key === "t") {
        e.preventDefault();
        newTab();
      } else if (mod && key === "w") {
        e.preventDefault();
        if (activeId) closeTab(activeId);
      } else if (mod && key === "tab") {
        e.preventDefault();
        const idx = tabs.findIndex((t) => t.id === activeId);
        if (idx >= 0 && tabs.length > 0) {
          const next = e.shiftKey
            ? (idx - 1 + tabs.length) % tabs.length
            : (idx + 1) % tabs.length;
          setActiveId(tabs[next].id);
        }
      } else if (mod && key === "a") {
        e.preventDefault();
        setSelected(new Set((active?.entries ?? []).map((x) => x.path)));
      } else if (mod && key === "c") {
        e.preventDefault();
        ops.copy();
      } else if (mod && key === "x") {
        e.preventDefault();
        ops.cut();
      } else if (mod && key === "v") {
        e.preventDefault();
        ops.paste();
      } else if (e.key === "F2" && active?.selected.size === 1 && !ops.busy) {
        e.preventDefault();
        ops.startRename();
      } else if (e.key === "Delete" && (active?.selected.size ?? 0) > 0 && !ops.busy) {
        e.preventDefault();
        ops.startDelete();
      } else if (e.key === "Escape") {
        e.preventDefault();
        if (storageOpen) setStorageOpen(false);
        else if (ops.pendingDelete) ops.cancelDelete();
        else if (ops.conflicts) ops.cancelConflicts();
        else if (ops.renaming) ops.cancelRename();
        else setSelected(new Set());
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [active, tabs, home, activeId, ops, updateTab, storageOpen]);

  function setSelected(next: Set<string>) {
    if (active) updateTab(active.id, { selected: next });
  }

  function open(entry: FileEntry) {
    if (!active) return;
    if (entry.isDirectory) {
      navigate(entry.path);
      return;
    }
    openFile(entry.path)
      .then(() => setOpenError(""))
      .catch((e) => setOpenError(String(e)));
  }

  // explicit navigation = load + history record; reloads/new tabs skip
  // the record (they are not navigation events)
  function navigate(path: string) {
    if (!active) return;
    load(active.id, path);
    recents.record(path);
  }

  // reveal = go to the containing folder; load() clears selection, so
  // location is shown by navigation alone
  function reveal(path: string) {
    const i = path.lastIndexOf("/");
    navigate(i > 0 ? path.slice(0, i) : "/");
    setStorageOpen(false);
  }

  if (!active) {
    return (
      <AppShell
        home={home}
        currentPath=""
        onNavigate={() => {}}
        bookmarks={bookmarks.bookmarks}
        bookmarkUnavailable={bookmarks.unavailable}
        onAddBookmark={() => {}}
        onRemoveBookmark={bookmarks.remove}
        recents={recents.recents}
        recentsUnavailable={recents.unavailable}
        onClearRecents={recents.clear}
        onOpenStorage={() => {}}
      >
        <p className={bootError ? "status error" : "status"} role={bootError ? "alert" : undefined}>
          {bootError || "Loading…"}
        </p>
      </AppShell>
    );
  }

  const searchActive = active.appliedQuery !== "";
  const searchDone = searchActive && active.search.state === "done" && active.search.result !== null;
  const results = searchDone ? active.search.result!.results : null;
  const source = results ?? active.entries;
  const filtered = applyFilter(source, active.filter);
  const selected = active.selected;
  const status = active.status;
  const error = active.error;

  return (
    <AppShell
      home={home}
      currentPath={active.path}
      onNavigate={navigate}
      bookmarks={bookmarks.bookmarks}
      bookmarkUnavailable={bookmarks.unavailable}
      onAddBookmark={() => bookmarks.add(active.path)}
      onRemoveBookmark={bookmarks.remove}
      recents={recents.recents}
      recentsUnavailable={recents.unavailable}
      onClearRecents={recents.clear}
      onOpenStorage={() => setStorageOpen(true)}
    >
      <TabStrip
        tabs={tabs}
        activeId={activeId}
        onActivate={setActiveId}
        onClose={closeTab}
        onNew={newTab}
      />
      {storageOpen ? (
        <StoragePanel
          root={active.path}
          onClose={() => setStorageOpen(false)}
          onReveal={reveal}
        />
      ) : (
        <>
          {status === "ok" && (
        <Toolbar
          canCopy={selected.size > 0}
          canPaste={ops.clipboard !== null}
          canRename={selected.size === 1}
          disabled={ops.busy || ops.conflicts !== null || ops.pendingDelete !== null}
          busy={ops.busy}
          renaming={ops.renaming !== null}
          feedback={ops.feedback}
          clipboard={ops.clipboard}
          searchQuery={active.query}
          onSearch={(q) => updateTab(active.id, { query: q })}
          onCopy={ops.copy}
          onCut={ops.cut}
          onPaste={ops.paste}
          onRename={ops.startRename}
          onDelete={ops.startDelete}
        />
      )}
      {status === "ok" && ops.pendingDelete && (
        <DeleteBar
          count={ops.pendingDelete.length}
          onConfirm={ops.confirmDelete}
          onCancel={ops.cancelDelete}
        />
      )}
      {status === "ok" && ops.conflicts && (
        <ConflictBar
          names={ops.conflicts.names}
          onKeepBoth={ops.keepBoth}
          onCancel={ops.cancelConflicts}
        />
      )}
      {status === "loading" && <p className="status">Loading…</p>}
      {status === "error" && (
        <p className="status error" role="alert">
          {error}
        </p>
      )}
      {status === "ok" && openError && (
        <p className="status error" role="alert">
          {openError}
        </p>
      )}
      {status === "ok" && searchActive && active.search.state === "searching" && (
        <p className="status" role="status">
          Searching…
        </p>
      )}
      {status === "ok" && searchActive && active.search.state === "error" && (
        <p className="status error" role="alert">
          {active.search.error}
        </p>
      )}
      {status === "ok" && searchDone && results && results.length > 0 && (
        <p className="status" role="status">
          {filtered.length === results.length
            ? `${results.length} match${results.length === 1 ? "" : "es"}`
            : `${filtered.length} of ${results.length} matches`}
          {active.search.result!.truncated && " · first 500 shown"}
          {active.search.result!.skipped > 0 && " · some folders could not be searched"}
        </p>
      )}
      {status === "ok" && source.length > 0 && (
        <FilterBar
          filter={active.filter}
          extensions={extensionsOf(source, active.filter)}
          onChange={(f) => updateTab(active.id, { filter: f })}
          onReset={() => updateTab(active.id, { filter: DEFAULT_FILTER })}
        />
      )}
      {status === "ok" &&
        (searchDone && results && results.length === 0 ? (
          <EmptyDirectory message={`No matches for “${active.appliedQuery}”.`} />
        ) : source.length === 0 ? (
          <EmptyDirectory />
        ) : filtered.length === 0 ? (
          <EmptyDirectory message="No items match the current filter." />
        ) : (
          <FileList
            entries={sortEntries(filtered, active.sort)}
            selected={selected}
            renaming={ops.renaming}
            sort={active.sort}
            locationRoot={searchDone ? active.path : null}
            onChangeSelection={setSelected}
            onOpen={open}
            onSort={(by) => updateTab(active.id, (t) => ({ sort: nextSort(t.sort, by) }))}
            onSubmitRename={ops.completeRename}
            onCancelRename={ops.cancelRename}
          />
        ))}
        </>
      )}
    </AppShell>
  );
}

export default App;
