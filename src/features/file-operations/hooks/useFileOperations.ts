import { useEffect, useState } from "react";
import { copyItems } from "../services/operations";

export interface Feedback {
  kind: "ok" | "error";
  text: string;
}

interface PendingConflicts {
  sources: string[];
  names: string[];
}

export function useFileOperations({
  destPath,
  selected,
  reload,
}: {
  destPath: string;
  selected: string[];
  reload: () => void;
}) {
  const [clipboard, setClipboard] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback | null>(null);
  const [conflicts, setConflicts] = useState<PendingConflicts | null>(null);

  // a pending conflict targets the old directory; drop it on navigation
  useEffect(() => {
    setConflicts(null);
    setFeedback(null);
  }, [destPath]);

  function copy() {
    if (selected.length === 0) return;
    setClipboard(selected);
    setFeedback({ kind: "ok", text: `Copied ${selected.length} item(s)` });
  }

  async function run(sources: string[]) {
    const report = await copyItems(sources, destPath, false);
    if (report.copied > 0) reload();
    if (report.failures.length > 0) {
      setFeedback({
        kind: "error",
        text:
          report.copied > 0
            ? `Copied ${report.copied}, failed ${report.failures.length}: ${report.failures[0].message}`
            : `Paste failed: ${report.failures[0].message}`,
      });
    } else {
      setFeedback({ kind: "ok", text: `Pasted ${report.copied} item(s)` });
    }
  }

  async function paste() {
    if (busy || conflicts || clipboard.length === 0) return;
    setBusy(true);
    setFeedback(null);
    try {
      const check = await copyItems(clipboard, destPath, true);
      if (check.failures.length > 0) {
        setFeedback({ kind: "error", text: check.failures[0].message });
        return;
      }
      if (check.conflicts.length > 0) {
        setConflicts({ sources: clipboard, names: check.conflicts });
        return;
      }
      await run(clipboard);
    } catch (e) {
      setFeedback({ kind: "error", text: String(e) });
    } finally {
      setBusy(false);
    }
  }

  async function keepBoth() {
    if (!conflicts || busy) return;
    const sources = conflicts.sources;
    setConflicts(null);
    setBusy(true);
    try {
      await run(sources);
    } catch (e) {
      setFeedback({ kind: "error", text: String(e) });
    } finally {
      setBusy(false);
    }
  }

  function cancelConflicts() {
    setConflicts(null);
    setFeedback(null);
  }

  return {
    clipboard,
    busy,
    feedback,
    conflicts,
    copy,
    paste,
    keepBoth,
    cancelConflicts,
  };
}
