import { invoke } from "@tauri-apps/api/core";
import type { FileEntry } from "../types/file";

export function getHomeDirectory(): Promise<string> {
  return invoke<string>("get_home_directory");
}

export function listDirectory(path: string): Promise<FileEntry[]> {
  return invoke<FileEntry[]>("list_directory", { path });
}

export function openFile(path: string): Promise<void> {
  return invoke<void>("open_file", { path });
}
