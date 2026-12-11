import type { FileEntry } from "./types/file";
import { extension } from "./sort";

export type KindFilter = "all" | "folders" | "files";

export interface FilterState {
  kind: KindFilter;
  ext: string; // "" = all types
}

export const DEFAULT_FILTER: FilterState = { kind: "all", ext: "" };

export function applyFilter(entries: FileEntry[], filter: FilterState): FileEntry[] {
  return entries.filter((e) => {
    if (filter.kind === "folders" && !e.isDirectory) return false;
    if (filter.kind === "files" && e.isDirectory) return false;
    if (filter.ext && (e.isDirectory || extension(e.name) !== filter.ext)) return false;
    return true;
  });
}

export function extensionsOf(entries: FileEntry[]): string[] {
  const seen = new Set<string>();
  for (const e of entries) {
    if (e.isDirectory) continue;
    const ext = extension(e.name);
    if (ext) seen.add(ext);
  }
  return [...seen].sort();
}
