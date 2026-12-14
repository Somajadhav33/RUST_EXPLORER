import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export interface StorageProgress {
  scanId: string;
  files: number;
  dirs: number;
}

export interface FolderSummary {
  name: string;
  path: string;
  files: number;
  bytes: number;
}

export interface CategoryUsage {
  name: string;
  bytes: number;
  files: number;
}

export interface StorageAnalysis {
  files: number;
  dirs: number;
  bytes: number;
  skipped: number;
  partial: boolean;
  cancelled: boolean;
  durationMs: number;
  topFolders: FolderSummary[];
  categories: CategoryUsage[];
}

export interface LargeFile {
  path: string;
  name: string;
  size: number;
  modifiedMs: number | null;
}

export interface LargeFileScan {
  files: LargeFile[];
  threshold: number;
  scannedFiles: number;
  scannedBytes: number;
  skipped: number;
  partial: boolean;
  cancelled: boolean;
  truncated: boolean;
  durationMs: number;
}

export interface DuplicateFile {
  path: string;
  name: string;
  modifiedMs: number | null;
}

export interface DuplicateGroup {
  size: number;
  redundantBytes: number;
  files: DuplicateFile[];
}

export interface DuplicateScan {
  groups: DuplicateGroup[];
  redundantBytes: number;
  scannedFiles: number;
  scannedBytes: number;
  skipped: number;
  changed: number;
  partial: boolean;
  cancelled: boolean;
  durationMs: number;
}

export function analyzeStorage(root: string, scanId: string): Promise<StorageAnalysis> {
  return invoke<StorageAnalysis>("analyze_storage", { root, scanId });
}

export function findLargeFiles(
  root: string,
  threshold: number,
  scanId: string,
): Promise<LargeFileScan> {
  return invoke<LargeFileScan>("find_large_files", { root, threshold, scanId });
}

export function findDuplicates(root: string, scanId: string): Promise<DuplicateScan> {
  return invoke<DuplicateScan>("find_duplicates", { root, scanId });
}

export function cancelStorageScan(scanId: string): Promise<boolean> {
  return invoke<boolean>("cancel_storage_scan", { scanId });
}

export function onStorageProgress(cb: (p: StorageProgress) => void): Promise<() => void> {
  return listen<StorageProgress>("storage://progress", (event) => cb(event.payload));
}
