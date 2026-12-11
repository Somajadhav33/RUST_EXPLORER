import { useEffect, useState } from "react";
import { AppShell } from "./components/layout/AppShell";
import { EmptyDirectory } from "./features/explorer/components/EmptyDirectory";
import { FileList } from "./features/explorer/components/FileList";
import { useDirectory } from "./features/explorer/hooks/useDirectory";
import { applyFilter, DEFAULT_FILTER, extensionsOf, type FilterState } from "./features/explorer/filter";
import { FilterBar } from "./features/explorer/components/FilterBar";
import { nextSort, sortEntries, type SortState } from "./features/explorer/sort";
import { openFile } from "./features/explorer/services/explorer";
import type { FileEntry } from "./features/explorer/types/file";
import { ConflictBar, DeleteBar, Toolbar } from "./features/file-operations/components/Toolbar";
import { useFileOperations } from "./features/file-operations/hooks/useFileOperations";
import "./App.css";

function App() {
  const { home, path, entries, status, error, load } = useDirectory();
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [openError, setOpenError] = useState("");
  const [sort, setSort] = useState<SortState>({ by: "name", dir: "asc" });
  const [filter, setFilter] = useState<FilterState>(DEFAULT_FILTER);
  const ops = useFileOperations({
    destPath: path,
    selected: [...selected],
    reload: () => load(path),
  });

  // a fresh listing invalidates selection (navigation or refresh)
  useEffect(() => {
    setSelected(new Set());
  }, [entries]);

  useEffect(() => {
    setOpenError("");
    setFilter(DEFAULT_FILTER);
  }, [path]);

  useEffect(() => {
    function onKey(e: KeyboardEvent) {
      const target = e.target as HTMLElement;
      if (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable)
        return;

      const mod = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();

      if (mod && key === "a") {
        e.preventDefault();
        setSelected(new Set(entries.map((x) => x.path)));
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
  }, [entries, selected, ops]);

  function open(entry: FileEntry) {
    if (entry.isDirectory) {
      load(entry.path);
      return;
    }
    openFile(entry.path)
      .then(() => setOpenError(""))
      .catch((e) => setOpenError(String(e)));
  }

  const filtered = applyFilter(entries, filter);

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
      {status === "ok" && entries.length > 0 && (
        <FilterBar
          filter={filter}
          extensions={extensionsOf(entries, filter)}
          onChange={setFilter}
          onReset={() => setFilter(DEFAULT_FILTER)}
        />
      )}
      {status === "ok" &&
        (entries.length === 0 ? (
          <EmptyDirectory />
        ) : filtered.length === 0 ? (
          <EmptyDirectory message="No items match the current filter." />
        ) : (
          <FileList
            entries={sortEntries(filtered, sort)}
            selected={selected}
            renaming={ops.renaming}
            sort={sort}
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
