import type { FileEntry } from "../types/file";
import { FileIcon } from "./FileIcon";

export function formatSize(bytes: number | null): string {
  if (bytes === null) return "—";
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(1)} ${units[unit]}`;
}

export function formatDate(ms: number | null): string {
  return ms === null ? "—" : new Date(ms).toLocaleString();
}

function fileType(entry: FileEntry): string {
  if (entry.isDirectory) return "Folder";
  const dot = entry.name.lastIndexOf(".");
  return dot > 0 ? entry.name.slice(dot + 1).toUpperCase() : "File";
}

export function FileRow({
  entry,
  selected,
  onSelect,
  onOpen,
}: {
  entry: FileEntry;
  selected: boolean;
  onSelect: (path: string) => void;
  onOpen: (entry: FileEntry) => void;
}) {
  return (
    <tr
      className={selected ? "selected" : undefined}
      onClick={() => onSelect(entry.path)}
      onDoubleClick={() => onOpen(entry)}
    >
      <td className="name">
        <FileIcon name={entry.name} isDirectory={entry.isDirectory} />
        {entry.name}
      </td>
      <td>{fileType(entry)}</td>
      <td className="num">{entry.isDirectory ? "—" : formatSize(entry.sizeBytes)}</td>
      <td className="num">{formatDate(entry.modifiedAt)}</td>
    </tr>
  );
}
