import { invoke } from "@tauri-apps/api/core";
import type { FileEntry, SearchResult } from "../types/file";

export function getHomeDirectory(): Promise<string> {
  return invoke<string>("get_home_directory");
}

export function listDirectory(path: string): Promise<FileEntry[]> {
  return invoke<FileEntry[]>("list_directory", { path });
}

export function openFile(path: string): Promise<void> {
  return invoke<void>("open_file", { path });
}

export function searchDirectory(root: string, query: string): Promise<SearchResult> {
  return invoke<SearchResult>("search_directory", { root, query });
}
