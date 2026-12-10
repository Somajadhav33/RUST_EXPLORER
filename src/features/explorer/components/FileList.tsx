import { useEffect, useState } from "react";
import type { FileEntry } from "../types/file";
import type { SortBy, SortState } from "../sort";
import { FileRow } from "./FileRow";

export function FileList({
  entries,
  selected,
  renaming,
  sort,
  onChangeSelection,
  onOpen,
  onSort,
  onSubmitRename,
  onCancelRename,
}: {
  entries: FileEntry[];
  selected: Set<string>;
  renaming: string | null;
  sort: SortState;
  onChangeSelection: (next: Set<string>) => void;
  onOpen: (entry: FileEntry) => void;
  onSort: (by: SortBy) => void;
  onSubmitRename: (newName: string) => void;
  onCancelRename: () => void;
}) {
  const [anchor, setAnchor] = useState("");

  // a fresh listing invalidates shift-range anchors
  useEffect(() => {
    setAnchor("");
  }, [entries]);

  function header(label: string, by: SortBy) {
    const active = sort.by === by;
    return (
      <th
        onClick={() => onSort(by)}
        aria-sort={active ? (sort.dir === "asc" ? "ascending" : "descending") : undefined}
      >
        {label}
        {active && <span className="sort-arrow">{sort.dir === "asc" ? " ↑" : " ↓"}</span>}
      </th>
    );
  }

  function handleClick(entry: FileEntry, e: React.MouseEvent) {
    const index = entries.findIndex((x) => x.path === entry.path);

    if (e.shiftKey && anchor) {
      const from = entries.findIndex((x) => x.path === anchor);
      if (from >= 0) {
        const [lo, hi] = from <= index ? [from, index] : [index, from];
        const range = entries.slice(lo, hi + 1).map((x) => x.path);
        onChangeSelection(
          e.ctrlKey || e.metaKey ? new Set([...selected, ...range]) : new Set(range),
        );
        return;
      }
    }

    if (e.ctrlKey || e.metaKey) {
      const next = new Set(selected);
      if (next.has(entry.path)) next.delete(entry.path);
      else next.add(entry.path);
      onChangeSelection(next);
      setAnchor(entry.path);
      return;
    }

    onChangeSelection(new Set([entry.path]));
    setAnchor(entry.path);
  }

  return (
    <table className="file-table">
      <thead>
        <tr>
          {header("Name", "name")}
          {header("Type", "type")}
          {header("Size", "size")}
          {header("Modified", "modified")}
        </tr>
      </thead>
      <tbody>
        {entries.map((entry) => (
          <FileRow
            key={entry.path}
            entry={entry}
            selected={selected.has(entry.path)}
            renaming={renaming === entry.path}
            onClick={(e) => handleClick(entry, e)}
            onDoubleClick={() => onOpen(entry)}
            onSubmitRename={onSubmitRename}
            onCancelRename={onCancelRename}
          />
        ))}
      </tbody>
    </table>
  );
}
