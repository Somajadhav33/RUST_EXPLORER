import { useCallback, useEffect, useRef, useState } from "react";
import {
  analyzeStorage,
  cancelStorageScan,
  findDuplicates,
  findLargeFiles,
  onStorageProgress,
} from "../services/storage";
import type {
  DuplicateScan,
  LargeFileScan,
  StorageAnalysis,
  StorageProgress,
} from "../services/storage";

type Kind = "analysis" | "large" | "duplicates";

export type ScanResult<T> =
  | { phase: "idle" }
  | { phase: "running" }
  | { phase: "done"; data: T }
  | { phase: "error"; message: string };

const MB = 1024 * 1024;

function invokeKind(kind: Kind, root: string, thresholdMb: number, scanId: string): Promise<unknown> {
  if (kind === "analysis") return analyzeStorage(root, scanId);
  if (kind === "large") return findLargeFiles(root, thresholdMb * MB, scanId);
  return findDuplicates(root, scanId);
}

export function useStorage(root: string) {
  const [analysis, setAnalysis] = useState<ScanResult<StorageAnalysis>>({ phase: "idle" });
  const [large, setLarge] = useState<ScanResult<LargeFileScan>>({ phase: "idle" });
  const [duplicates, setDuplicates] = useState<ScanResult<DuplicateScan>>({ phase: "idle" });
  const [active, setActive] = useState<Kind | null>(null);
  const [progress, setProgress] = useState<StorageProgress | null>(null);
  const [thresholdMb, setThresholdMb] = useState(100);
  const scanIdRef = useRef<string | null>(null);

  // progress events count only for the scan this view owns
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;
    onStorageProgress((p) => {
      if (scanIdRef.current === p.scanId) setProgress(p);
    }).then((fn) => {
      if (disposed) fn();
      else unlisten = fn;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  // a new root invalidates every result and cancels a running scan
  useEffect(() => {
    setAnalysis({ phase: "idle" });
    setLarge({ phase: "idle" });
    setDuplicates({ phase: "idle" });
    setProgress(null);
    if (scanIdRef.current) {
      cancelStorageScan(scanIdRef.current).catch(() => {});
      scanIdRef.current = null;
      setActive(null);
    }
  }, [root]);

  const start = useCallback(
    async (kind: Kind) => {
      if (!root || scanIdRef.current) return;
      const scanId = crypto.randomUUID();
      scanIdRef.current = scanId;
      const set = (r: ScanResult<unknown>) => {
        if (kind === "analysis") setAnalysis(r as ScanResult<StorageAnalysis>);
        else if (kind === "large") setLarge(r as ScanResult<LargeFileScan>);
        else setDuplicates(r as ScanResult<DuplicateScan>);
      };
      set({ phase: "running" });
      setProgress(null);
      setActive(kind);
      try {
        const data = await invokeKind(kind, root, thresholdMb, scanId);
        if (scanIdRef.current !== scanId) return;
        set({ phase: "done", data });
      } catch (e) {
        if (scanIdRef.current !== scanId) return;
        set({ phase: "error", message: e instanceof Error ? e.message : String(e) });
      } finally {
        if (scanIdRef.current === scanId) {
          scanIdRef.current = null;
          setActive(null);
        }
      }
    },
    [root, thresholdMb],
  );

  const cancel = useCallback(() => {
    if (!scanIdRef.current) return;
    cancelStorageScan(scanIdRef.current).catch(() => {});
  }, []);

  return {
    analysis,
    large,
    duplicates,
    active,
    progress,
    thresholdMb,
    setThresholdMb,
    start,
    cancel,
  };
}
