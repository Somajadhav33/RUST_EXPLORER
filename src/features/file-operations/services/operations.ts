import { invoke } from "@tauri-apps/api/core";

export interface OpFailure {
  path: string;
  message: string;
}

export interface CopyReport {
  conflicts: string[];
  copied: number;
  failures: OpFailure[];
}

export function copyItems(sources: string[], dest: string, dryRun: boolean): Promise<CopyReport> {
  return invoke<CopyReport>("copy_items", { sources, dest, dryRun });
}

export function moveItems(sources: string[], dest: string, dryRun: boolean): Promise<CopyReport> {
  return invoke<CopyReport>("move_items", { sources, dest, dryRun });
}

export function renameItem(path: string, newName: string): Promise<void> {
  return invoke<void>("rename_item", { path, newName });
}

export interface DeleteReport {
  deleted: number;
  failures: OpFailure[];
}

export function deleteItems(paths: string[]): Promise<DeleteReport> {
  return invoke<DeleteReport>("delete_items", { paths });
}
