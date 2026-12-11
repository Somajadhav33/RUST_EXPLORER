import type { FileEntry } from "./types/file";

export type SortBy = "name" | "type" | "size" | "modified";
export type SortDir = "asc" | "desc";

export interface SortState {
  by: SortBy;
  dir: SortDir;
}

export function nextSort(current: SortState, by: SortBy): SortState {
  return current.by === by
    ? { by, dir: current.dir === "asc" ? "desc" : "asc" }
    : { by, dir: "asc" };
}

function cmpStr(a: string, b: string): number {
  const la = a.toLowerCase();
  const lb = b.toLowerCase();
  return la < lb ? -1 : la > lb ? 1 : 0;
}

// missing metadata always sorts last, regardless of direction
function cmpOptNum(a: number | null, b: number | null, dir: SortDir): number {
  if (a === null && b === null) return 0;
  if (a === null) return 1;
  if (b === null) return -1;
  return dir === "asc" ? a - b : b - a;
}

export function extension(name: string): string {
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
}

export function sortEntries(entries: FileEntry[], sort: SortState): FileEntry[] {
  const sign = sort.dir === "asc" ? 1 : -1;
  return [...entries].sort((a, b) => {
    // folders first in every sort mode
    if (a.isDirectory !== b.isDirectory) return a.isDirectory ? -1 : 1;
    switch (sort.by) {
      case "name":
        return sign * cmpStr(a.name, b.name);
      case "type": {
        const c = cmpStr(extension(a.name), extension(b.name));
        return sign * (c !== 0 ? c : cmpStr(a.name, b.name));
      }
      case "size":
        return cmpOptNum(a.sizeBytes, b.sizeBytes, sort.dir);
      case "modified":
        return cmpOptNum(a.modifiedAt, b.modifiedAt, sort.dir);
    }
  });
}
