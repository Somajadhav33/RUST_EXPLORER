import { useEffect, useRef, useState } from "react";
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

export function fileType(entry: FileEntry): string {
  if (entry.isDirectory) return "Folder";
  const dot = entry.name.lastIndexOf(".");
  return dot > 0 ? entry.name.slice(dot + 1).toUpperCase() : "File";
}

export function FileRow({
  entry,
  selected,
  renaming,
  location,
  onClick,
  onDoubleClick,
  onSubmitRename,
  onCancelRename,
}: {
  entry: FileEntry;
  selected: boolean;
  renaming: boolean;
  location?: string;
  onClick: (e: React.MouseEvent) => void;
  onDoubleClick: () => void;
  onSubmitRename: (newName: string) => void;
  onCancelRename: () => void;
}) {
  return (
    <tr className={selected ? "selected" : undefined} onClick={onClick} onDoubleClick={onDoubleClick}>
      <td className="name">
        {renaming ? (
          <RenameInput initial={entry.name} onSubmit={onSubmitRename} onCancel={onCancelRename} />
        ) : (
          <>
            <FileIcon name={entry.name} isDirectory={entry.isDirectory} />
            {entry.name}
          </>
        )}
      </td>
      <td className="type">{fileType(entry)}</td>
      <td className="num">{entry.isDirectory ? "—" : formatSize(entry.sizeBytes)}</td>
      <td className="num">{formatDate(entry.modifiedAt)}</td>
      {location !== undefined && (
        <td className="location" title={location}>
          {location}
        </td>
      )}
    </tr>
  );
}

function RenameInput({
  initial,
  onSubmit,
  onCancel,
}: {
  initial: string;
  onSubmit: (newName: string) => void;
  onCancel: () => void;
}) {
  const [value, setValue] = useState(initial);
  const ref = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.focus();
    // select the stem so the visible extension is preserved by default
    const dot = initial.lastIndexOf(".");
    el.setSelectionRange(0, dot > 0 ? dot : initial.length);
  }, [initial]);

  return (
    <input
      ref={ref}
      className="rename-input"
      value={value}
      onChange={(e) => setValue(e.target.value)}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") onSubmit(value);
        else if (e.key === "Escape") onCancel();
      }}
      onBlur={onCancel}
    />
  );
}
