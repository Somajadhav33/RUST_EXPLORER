import { useEffect, useState } from "react";
import { validatePaths } from "../../bookmarks/services/bookmarks";
import { loadRecents, saveRecents } from "../services/recents";

const LIMIT = 20;

export function useRecents() {
  const [recents, setRecents] = useState<string[]>([]);
  const [unavailable, setUnavailable] = useState<Set<string>>(new Set());

  useEffect(() => {
    loadRecents()
      .then(setRecents)
      .catch(() => {});
  }, []);

  useEffect(() => {
    if (recents.length === 0) {
      setUnavailable(new Set());
      return;
    }
    let stale = false;
    validatePaths(recents)
      .then((ok) => {
        if (stale) return;
        setUnavailable(new Set(recents.filter((_, i) => !ok[i])));
      })
      .catch(() => {});
    return () => {
      stale = true;
    };
  }, [recents]);

  // most-recent-first; already at the top means nothing to do (also
  // prevents consecutive duplicates); capped at LIMIT
  // ponytail: record() reads recents from the render closure — safe for
  // one navigate() per event; switch to a functional update if code ever
  // batches two navigations in a single handler
  function record(path: string) {
    if (!path || recents[0] === path) return;
    const next = [path, ...recents.filter((p) => p !== path)].slice(0, LIMIT);
    setRecents(next);
    saveRecents(next).catch(() => {});
  }

  function clear() {
    setRecents([]);
    saveRecents([]).catch(() => {});
  }

  return { recents, unavailable, record, clear };
}
