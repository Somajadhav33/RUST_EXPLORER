import { useEffect, useState } from "react";
import { loadBookmarks, saveBookmarks, validatePaths } from "../services/bookmarks";

export function useBookmarks() {
  const [bookmarks, setBookmarks] = useState<string[]>([]);
  const [unavailable, setUnavailable] = useState<Set<string>>(new Set());

  useEffect(() => {
    loadBookmarks()
      .then(setBookmarks)
      .catch(() => {});
  }, []);

  // re-check availability whenever the list changes
  useEffect(() => {
    if (bookmarks.length === 0) {
      setUnavailable(new Set());
      return;
    }
    let stale = false;
    validatePaths(bookmarks)
      .then((ok) => {
        if (stale) return;
        setUnavailable(new Set(bookmarks.filter((_, i) => !ok[i])));
      })
      .catch(() => {});
    return () => {
      stale = true;
    };
  }, [bookmarks]);

  // paths come from the same listing code, so exact-string dedupe is
  // enough for normalized paths; write failures keep the in-memory list
  function add(path: string) {
    if (!path || bookmarks.includes(path)) return;
    const next = [path, ...bookmarks];
    setBookmarks(next);
    saveBookmarks(next).catch(() => {});
  }

  function remove(path: string) {
    const next = bookmarks.filter((b) => b !== path);
    setBookmarks(next);
    saveBookmarks(next).catch(() => {});
  }

  return { bookmarks, unavailable, add, remove };
}
