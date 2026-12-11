import type { FileEntry } from "./types/file";
import { extension } from "./sort";

export type KindFilter = "all" | "folders" | "files";

export interface FilterState {
  kind: KindFilter;
  ext: string; // "" = all types
  hidden: boolean; // show dotfiles
}

export const DEFAULT_FILTER: FilterState = { kind: "all", ext: "", hidden: false };

export function isHidden(name: string): boolean {
  return name.startsWith(".");
}

export function applyFilter(entries: FileEntry[], filter: FilterState): FileEntry[] {
  return entries.filter((e) => {
    if (!filter.hidden && isHidden(e.name)) return false;
    if (filter.kind === "folders" && !e.isDirectory) return false;
    if (filter.kind === "files" && e.isDirectory) return false;
    if (filter.ext && (e.isDirectory || extension(e.name) !== filter.ext)) return false;
    return true;
  });
}

export function extensionsOf(entries: FileEntry[], filter: FilterState): string[] {
  const seen = new Set<string>();
  for (const e of entries) {
    if (e.isDirectory) continue;
    if (!filter.hidden && isHidden(e.name)) continue;
    const ext = extension(e.name);
    if (ext) seen.add(ext);
  }
  return [...seen].sort();
}
