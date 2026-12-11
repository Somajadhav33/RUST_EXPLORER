import { useEffect, useState } from "react";
import { AppShell } from "./components/layout/AppShell";
import { EmptyDirectory } from "./features/explorer/components/EmptyDirectory";
import { FileList } from "./features/explorer/components/FileList";
import { useDirectory } from "./features/explorer/hooks/useDirectory";
import { applyFilter, DEFAULT_FILTER, extensionsOf, type FilterState } from "./features/explorer/filter";
import { FilterBar } from "./features/explorer/components/FilterBar";
import { nextSort, sortEntries, type SortState } from "./features/explorer/sort";
import { openFile, searchDirectory } from "./features/explorer/services/explorer";
import type { FileEntry, SearchResult } from "./features/explorer/types/file";
import { ConflictBar, DeleteBar, Toolbar } from "./features/file-operations/components/Toolbar";
import { useFileOperations } from "./features/file-operations/hooks/useFileOperations";
import "./App.css";

function App() {
  const { home, path, entries, status, error, load } = useDirectory();
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [openError, setOpenError] = useState("");
  const [sort, setSort] = useState<SortState>({ by: "name", dir: "asc" });
  const [filter, setFilter] = useState<FilterState>(DEFAULT_FILTER);
  const [query, setQuery] = useState("");
  const [appliedQuery, setAppliedQuery] = useState("");
  const [searchEpoch, setSearchEpoch] = useState(0);
  const [search, setSearch] = useState<{
    state: "idle" | "searching" | "done" | "error";
    result: SearchResult | null;
    error: string;
  }>({ state: "idle", result: null, error: "" });
  const ops = useFileOperations({
    destPath: path,
    selected: [...selected],
    reload: () => {
      load(path);
      setSearchEpoch((n) => n + 1); // file ops can change search results
    },
  });

  // a fresh listing invalidates selection (navigation or refresh)
  useEffect(() => {
    setSelected(new Set());
  }, [entries]);

  useEffect(() => {
    setOpenError("");
    setFilter(DEFAULT_FILTER);
  }, [path]);

  // debounce the search input
  useEffect(() => {
    const q = query.trim();
    if (!q) {
      setAppliedQuery("");
      return;
    }
    const t = setTimeout(() => setAppliedQuery(q), 250);
    return () => clearTimeout(t);
  }, [query]);

  // run the search; the cleanup flag stops stale responses from landing
  useEffect(() => {
    if (!appliedQuery) {
      setSearch({ state: "idle", result: null, error: "" });
      return;
    }
    let stale = false;
    setSearch((s) => ({ ...s, state: "searching" }));
    searchDirectory(path, appliedQuery)
      .then((result) => {
        if (!stale) setSearch({ state: "done", result, error: "" });
      })
      .catch((e) => {
        if (!stale) setSearch({ state: "error", result: null, error: String(e) });
      });
    return () => {
      stale = true;
    };
  }, [appliedQuery, path, searchEpoch]);

  const searchActive = appliedQuery !== "";
  const searchDone = searchActive && search.state === "done" && search.result !== null;
  const results = searchDone ? search.result!.results : null;
  const source = results ?? entries;
  const filtered = applyFilter(source, filter);

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      const target = e.target as HTMLElement;
      if (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable)
        return;

      const mod = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();

      if (mod && key === "a") {
        e.preventDefault();
        setSelected(new Set(source.map((x) => x.path)));
      } else if (mod && key === "c") {
        e.preventDefault();
        ops.copy();
      } else if (mod && key === "x") {
        e.preventDefault();
        ops.cut();
      } else if (mod && key === "v") {
        e.preventDefault();
        ops.paste();
      } else if (e.key === "F2" && selected.size === 1 && !ops.busy) {
        e.preventDefault();
        ops.startRename();
      } else if (e.key === "Delete" && selected.size > 0 && !ops.busy) {
        e.preventDefault();
        ops.startDelete();
      } else if (e.key === "Escape") {
        e.preventDefault();
        if (ops.pendingDelete) ops.cancelDelete();
        else if (ops.conflicts) ops.cancelConflicts();
        else if (ops.renaming) ops.cancelRename();
        else setSelected(new Set());
      }
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [source, selected, ops]);

  function open(entry: FileEntry) {
    if (entry.isDirectory) {
      load(entry.path);
      return;
    }
    openFile(entry.path)
      .then(() => setOpenError(""))
      .catch((e) => setOpenError(String(e)));
  }

  return (
    <AppShell home={home} currentPath={path} onNavigate={load}>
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
          searchQuery={query}
          onSearch={setQuery}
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
      {status === "ok" && searchActive && search.state === "searching" && (
        <p className="status" role="status">
          Searching…
        </p>
      )}
      {status === "ok" && searchActive && search.state === "error" && (
        <p className="status error" role="alert">
          {search.error}
        </p>
      )}
      {status === "ok" && searchDone && results && results.length > 0 && (
        <p className="status" role="status">
          {filtered.length === results.length
            ? `${results.length} match${results.length === 1 ? "" : "es"}`
            : `${filtered.length} of ${results.length} matches`}
          {search.result!.truncated && " · first 500 shown"}
          {search.result!.skipped > 0 && " · some folders could not be searched"}
        </p>
      )}
      {status === "ok" && source.length > 0 && (
        <FilterBar
          filter={filter}
          extensions={extensionsOf(source, filter)}
          onChange={setFilter}
          onReset={() => setFilter(DEFAULT_FILTER)}
        />
      )}
      {status === "ok" &&
        (searchDone && results && results.length === 0 ? (
          <EmptyDirectory message={`No matches for “${appliedQuery}”.`} />
        ) : source.length === 0 ? (
          <EmptyDirectory />
        ) : filtered.length === 0 ? (
          <EmptyDirectory message="No items match the current filter." />
        ) : (
          <FileList
            entries={sortEntries(filtered, sort)}
            selected={selected}
            renaming={ops.renaming}
            sort={sort}
            locationRoot={searchDone ? path : null}
            onChangeSelection={setSelected}
            onOpen={open}
            onSort={(by) => setSort((s) => nextSort(s, by))}
            onSubmitRename={ops.completeRename}
            onCancelRename={ops.cancelRename}
          />
        ))}
    </AppShell>
  );
}

export default App;
