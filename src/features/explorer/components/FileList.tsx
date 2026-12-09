import { useEffect, useState } from "react";
import type { FileEntry } from "../types/file";
import { FileRow } from "./FileRow";

export function FileList({
  entries,
  selected,
  renaming,
  onChangeSelection,
  onOpen,
  onSubmitRename,
  onCancelRename,
}: {
  entries: FileEntry[];
  selected: Set<string>;
  renaming: string | null;
  onChangeSelection: (next: Set<string>) => void;
  onOpen: (entry: FileEntry) => void;
  onSubmitRename: (newName: string) => void;
  onCancelRename: () => void;
}) {
  const [anchor, setAnchor] = useState("");

  // a fresh listing invalidates shift-range anchors
  useEffect(() => {
    setAnchor("");
  }, [entries]);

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
          <th>Name</th>
          <th>Type</th>
          <th>Size</th>
          <th>Modified</th>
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
