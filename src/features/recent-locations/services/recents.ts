import { invoke } from "@tauri-apps/api/core";

export function loadRecents(): Promise<string[]> {
  return invoke<string[]>("load_recents");
}

export function saveRecents(paths: string[]): Promise<void> {
  return invoke<void>("save_recents", { paths });
}
