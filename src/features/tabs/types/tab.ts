import type { FileEntry, SearchResult } from "../../explorer/types/file";
import type { FilterState } from "../../explorer/filter";
import { DEFAULT_FILTER } from "../../explorer/filter";
import type { SortState } from "../../explorer/sort";

export interface SearchState {
  state: "idle" | "searching" | "done" | "error";
  result: SearchResult | null;
  error: string;
}

export interface TabState {
  id: string;
  path: string;
  entries: FileEntry[];
  status: "loading" | "ok" | "error";
  error: string;
  selected: Set<string>;
  sort: SortState;
  filter: FilterState;
  query: string;
  appliedQuery: string;
  searchEpoch: number;
  search: SearchState;
}

export function makeTab(home: string): TabState {
  return {
    id: crypto.randomUUID(),
    path: home,
    entries: [],
    status: "loading",
    error: "",
    selected: new Set(),
    sort: { by: "name", dir: "asc" },
    filter: DEFAULT_FILTER,
    query: "",
    appliedQuery: "",
    searchEpoch: 0,
    search: { state: "idle", result: null, error: "" },
  };
}
