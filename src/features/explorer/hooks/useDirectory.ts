import { useCallback, useEffect, useState } from "react";
import { getHomeDirectory, listDirectory } from "../services/explorer";
import type { FileEntry } from "../types/file";

export type DirectoryStatus = "loading" | "ok" | "error";

export function useDirectory() {
  const [home, setHome] = useState("");
  const [path, setPath] = useState("");
  const [entries, setEntries] = useState<FileEntry[]>([]);
  const [status, setStatus] = useState<DirectoryStatus>("loading");
  const [error, setError] = useState("");

  const load = useCallback(async (target: string) => {
    setStatus("loading");
    try {
      const list = await listDirectory(target);
      setPath(target);
      setEntries(list);
      setStatus("ok");
    } catch (e) {
      setError(String(e));
      setStatus("error");
    }
  }, []);

  useEffect(() => {
    getHomeDirectory()
      .then((h) => {
        setHome(h);
        return load(h);
      })
      .catch((e) => {
        setError(String(e));
        setStatus("error");
      });
  }, [load]);

  // ponytail: no in-flight request guard; rapid clicks can show a stale listing.
  // Upgrade: abort/token check in load() if it ever happens in practice.
  return { home, path, entries, status, error, load };
}
