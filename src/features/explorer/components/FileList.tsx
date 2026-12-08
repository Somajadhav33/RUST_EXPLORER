import { useState } from "react";
import type { FileEntry } from "../types/file";
import { FileRow } from "./FileRow";

export function FileList({
  entries,
  onOpen,
}: {
  entries: FileEntry[];
  onOpen: (entry: FileEntry) => void;
}) {
  const [selected, setSelected] = useState("");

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
            selected={entry.path === selected}
            onSelect={setSelected}
            onOpen={onOpen}
          />
        ))}
      </tbody>
    </table>
  );
}
