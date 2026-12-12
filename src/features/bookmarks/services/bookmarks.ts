import { invoke } from "@tauri-apps/api/core";

export function loadBookmarks(): Promise<string[]> {
  return invoke<string[]>("load_bookmarks");
}

export function saveBookmarks(paths: string[]): Promise<void> {
  return invoke<void>("save_bookmarks", { paths });
}

export function validatePaths(paths: string[]): Promise<boolean[]> {
  return invoke<boolean[]>("validate_paths", { paths });
}
