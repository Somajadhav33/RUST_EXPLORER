import type { FileEntry } from "../../explorer/types/file";

export interface TabState {
  id: string;
  path: string;
  entries: FileEntry[];
  status: "loading" | "ok" | "error";
  error: string;
  selected: Set<string>;
}

export function makeTab(home: string): TabState {
  return {
    id: crypto.randomUUID(),
    path: home,
    entries: [],
    status: "loading",
    error: "",
    selected: new Set(),
  };
}
