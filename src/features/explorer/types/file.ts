export interface FileEntry {
  name: string;
  path: string;
  isDirectory: boolean;
  sizeBytes: number | null;
  modifiedAt: number | null;
}

export interface SearchResult {
  results: FileEntry[];
  truncated: boolean;
  skipped: number;
}
