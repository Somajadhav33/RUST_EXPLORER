import { invoke } from "@tauri-apps/api/core";

export interface RepositoryDetection {
  root: string | null;
}

export interface GitStatus {
  available: boolean;
  branch: string | null;
  detached: boolean;
  oid: string | null;
  clean: boolean;
  staged: number;
  modified: number;
  untracked: number;
  error: string | null;
}

export function detectRepository(path: string): Promise<RepositoryDetection> {
  return invoke<RepositoryDetection>("detect_repository", { path });
}

export function gitStatus(path: string): Promise<GitStatus> {
  return invoke<GitStatus>("git_status", { path });
}

export function detectProjectTypes(path: string): Promise<string[]> {
  return invoke<string[]>("detect_project_types", { path });
}

export function openInTerminal(path: string): Promise<void> {
  return invoke<void>("open_in_terminal", { path });
}

export function openInEditor(path: string): Promise<void> {
  return invoke<void>("open_in_editor", { path });
}
