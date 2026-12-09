import { useEffect, useState } from "react";
import {
  copyItems,
  deleteItems,
  moveItems,
  renameItem,
  type CopyReport,
} from "../services/operations";

export interface Feedback {
  kind: "ok" | "error";
  text: string;
}

export type ClipboardMode = "copy" | "cut";

export interface Clipboard {
  mode: ClipboardMode;
  paths: string[];
}

interface PendingConflicts {
  sources: string[];
  names: string[];
  mode: ClipboardMode;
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
  const [clipboard, setClipboard] = useState<Clipboard | null>(null);
  const [busy, setBusy] = useState(false);
  const [feedback, setFeedback] = useState<Feedback | null>(null);
  const [conflicts, setConflicts] = useState<PendingConflicts | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [pendingDelete, setPendingDelete] = useState<string[] | null>(null);

  // a pending conflict targets the old directory; drop it on navigation
  useEffect(() => {
    setConflicts(null);
    setFeedback(null);
    setRenaming(null);
    setPendingDelete(null);
  }, [destPath]);

  function copy() {
    if (selected.length === 0) return;
    setClipboard({ mode: "copy", paths: selected });
    setFeedback({ kind: "ok", text: `Copied ${selected.length} item(s)` });
  }

  function cut() {
    if (selected.length === 0) return;
    setClipboard({ mode: "cut", paths: selected });
    setFeedback({ kind: "ok", text: `Cut ${selected.length} item(s)` });
  }

  function transfer(sources: string[], mode: ClipboardMode, dryRun: boolean): Promise<CopyReport> {
    return mode === "cut"
      ? moveItems(sources, destPath, dryRun)
      : copyItems(sources, destPath, dryRun);
  }

  async function run(sources: string[], mode: ClipboardMode) {
    const report = await transfer(sources, mode, false);
    if (report.copied > 0) reload();
    if (mode === "cut") {
      // keep only what failed so a retry moves the rest
      setClipboard(
        report.failures.length === 0
          ? null
          : { mode, paths: report.failures.map((f) => f.path) },
      );
    }
    if (report.failures.length > 0) {
      setFeedback({
        kind: "error",
        text:
          report.copied > 0
            ? `${report.copied} succeeded, ${report.failures.length} failed: ${report.failures[0].message}`
            : `${mode === "cut" ? "Move" : "Paste"} failed: ${report.failures[0].message}`,
      });
    } else {
      setFeedback({
        kind: "ok",
        text: `${mode === "cut" ? "Moved" : "Pasted"} ${report.copied} item(s)`,
      });
    }
  }

  async function paste() {
    if (busy || conflicts || !clipboard) return;
    const { mode, paths } = clipboard;
    setBusy(true);
    setFeedback(null);
    try {
      const check = await transfer(paths, mode, true);
      if (check.failures.length > 0) {
        setFeedback({ kind: "error", text: check.failures[0].message });
        return;
      }
      if (check.conflicts.length > 0) {
        setConflicts({ sources: paths, names: check.conflicts, mode });
        return;
      }
      await run(paths, mode);
    } catch (e) {
      setFeedback({ kind: "error", text: String(e) });
    } finally {
      setBusy(false);
    }
  }

  async function keepBoth() {
    if (!conflicts || busy) return;
    const { sources, mode } = conflicts;
    setConflicts(null);
    setBusy(true);
    try {
      await run(sources, mode);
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

  function startRename() {
    if (selected.length !== 1 || busy || conflicts) return;
    setRenaming(selected[0]);
    setFeedback(null);
  }

  async function completeRename(newName: string) {
    const target = renaming;
    setRenaming(null);
    if (!target) return;
    if (newName === target.split("/").pop()) return;
    setBusy(true);
    try {
      await renameItem(target, newName);
      reload();
      setFeedback({ kind: "ok", text: `Renamed to "${newName}"` });
    } catch (e) {
      setFeedback({ kind: "error", text: String(e) });
    } finally {
      setBusy(false);
    }
  }

  function cancelRename() {
    setRenaming(null);
  }

  function startDelete() {
    if (selected.length === 0 || busy || conflicts || renaming) return;
    setPendingDelete(selected);
    setFeedback(null);
  }

  function cancelDelete() {
    setPendingDelete(null);
  }

  async function confirmDelete() {
    if (!pendingDelete || busy) return;
    const paths = pendingDelete;
    setPendingDelete(null);
    setBusy(true);
    try {
      const report = await deleteItems(paths);
      if (report.deleted > 0) reload();
      if (report.failures.length > 0) {
        setFeedback({
          kind: "error",
          text:
            report.deleted > 0
              ? `Deleted ${report.deleted}, failed ${report.failures.length}: ${report.failures[0].message}`
              : `Delete failed: ${report.failures[0].message}`,
        });
      } else {
        setFeedback({ kind: "ok", text: `Deleted ${report.deleted} item(s)` });
      }
    } catch (e) {
      setFeedback({ kind: "error", text: String(e) });
    } finally {
      setBusy(false);
    }
  }

  return {
    clipboard,
    busy,
    feedback,
    conflicts,
    renaming,
    pendingDelete,
    copy,
    cut,
    paste,
    keepBoth,
    cancelConflicts,
    startRename,
    completeRename,
    cancelRename,
    startDelete,
    confirmDelete,
    cancelDelete,
  };
}
