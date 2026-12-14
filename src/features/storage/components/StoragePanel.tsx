import { useMemo, useState } from "react";
import { openFile } from "../../explorer/services/explorer";
import { useStorage } from "../hooks/useStorage";
import type { DuplicateScan, LargeFileScan, StorageAnalysis } from "../services/storage";
import { formatBytes, formatCount, formatDuration, percentOf } from "../utils/format";

type SortKey = "size" | "name" | "modified";
interface Sort {
  key: SortKey;
  dir: "asc" | "desc";
}

function stateLabel(s: { cancelled: boolean; partial: boolean }): string {
  if (s.cancelled) return "Cancelled — partial results";
  if (s.partial) return "Partial — some entries could not be measured";
  return "Complete";
}

function when(ms: number | null): string {
  return ms ? new Date(ms).toLocaleString() : "—";
}

function StateBadge({ s }: { s: { cancelled: boolean; partial: boolean } }) {
  const warning = s.cancelled || s.partial;
  return <span className={`badge ${warning ? "is-warning" : "is-ok"}`}>{stateLabel(s)}</span>;
}

function Metrics({ items }: { items: [string, string][] }) {
  return (
    <div className="metrics">
      {items.map(([value, label]) => (
        <div className="metric" key={label}>
          <span className="metric-value">{value}</span>
          <span className="metric-label">{label}</span>
        </div>
      ))}
    </div>
  );
}

function AnalysisBlock({ a }: { a: StorageAnalysis }) {
  return (
    <div className="storage-block">
      <h3>Analyze Storage</h3>
      <p className="storage-summary">
        <StateBadge s={a} />
      </p>
      <Metrics
        items={[
          [formatCount(a.files), "files"],
          [formatCount(a.dirs), "folders"],
          [formatBytes(a.bytes), "apparent size"],
          [formatDuration(a.durationMs), "duration"],
          ...(a.skipped > 0 ? [[formatCount(a.skipped), "unreadable"] as [string, string]] : []),
        ]}
      />
      {a.categories.length > 0 && (
        <div className="cat-chart" role="list" aria-label="Usage by category">
          {a.categories.map((c) => {
            const pct = percentOf(c.bytes, a.bytes);
            return (
              <div className="cat-row" key={c.name} role="listitem">
                <span className="cat-name" title={c.name}>
                  {c.name}
                </span>
                <span className="cat-bar" aria-hidden="true">
                  <span
                    className="cat-fill"
                    style={{ width: pct === null ? "0%" : `${pct}%` }}
                  />
                </span>
                <span className="cat-value">
                  {formatBytes(c.bytes)}
                  {pct !== null && ` · ${pct.toFixed(1)}%`} · {formatCount(c.files)} files
                </span>
              </div>
            );
          })}
        </div>
      )}
      {a.topFolders.length > 0 && (
        <table className="file-table storage-table">
          <thead>
            <tr>
              <th>Top-level folder</th>
              <th>Files</th>
              <th>Size</th>
            </tr>
          </thead>
          <tbody>
            {a.topFolders.map((f) => (
              <tr key={f.path} title={f.path}>
                <td>{f.name}</td>
                <td>{formatCount(f.files)}</td>
                <td>{formatBytes(f.bytes)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

function LargeBlock({
  scan,
  sort,
  onSort,
  onOpen,
  onReveal,
}: {
  scan: LargeFileScan;
  sort: Sort;
  onSort: (key: SortKey) => void;
  onOpen: (path: string) => void;
  onReveal: (path: string) => void;
}) {
  const rows = useMemo(() => {
    const out = [...scan.files];
    out.sort((a, b) => {
      let c = 0;
      if (sort.key === "size") c = a.size - b.size;
      else if (sort.key === "name") c = a.name.localeCompare(b.name);
      else c = (a.modifiedMs ?? 0) - (b.modifiedMs ?? 0);
      return sort.dir === "asc" ? c : -c;
    });
    return out;
  }, [scan.files, sort]);

  const head = (label: string, key: SortKey) => {
    const on = sort.key === key;
    return (
      <button type="button" onClick={() => onSort(key)}>
        {label}
        {on ? (sort.dir === "asc" ? " ▲" : " ▼") : ""}
      </button>
    );
  };

  return (
    <div className="storage-block">
      <h3>Large files (≥ {formatBytes(scan.threshold)})</h3>
      <p className="storage-summary">
        <StateBadge s={scan} />
      </p>
      <Metrics
        items={[
          [formatCount(scan.scannedFiles), "files scanned"],
          [`${formatCount(scan.files.length)}${scan.truncated ? "+" : ""}`, "shown"],
          [formatBytes(scan.scannedBytes), "scanned"],
          [formatDuration(scan.durationMs), "duration"],
        ]}
      />
      {scan.truncated && (
        <p className="status">Showing the first {formatCount(scan.files.length)} matches.</p>
      )}
      {rows.length === 0 ? (
        <p className="status">No files at or above the threshold.</p>
      ) : (
        <table className="file-table storage-table">
          <thead>
            <tr>
              <th>{head("Name", "name")}</th>
              <th>{head("Size", "size")}</th>
              <th>{head("Modified", "modified")}</th>
              <th aria-label="Actions" />
            </tr>
          </thead>
          <tbody>
            {rows.map((f) => (
              <tr key={f.path}>
                <td title={f.path}>{f.name}</td>
                <td>{formatBytes(f.size)}</td>
                <td>{when(f.modifiedMs)}</td>
                <td>
                  <span className="row-actions">
                    <button type="button" onClick={() => onOpen(f.path)}>
                      Open
                    </button>
                    <button type="button" onClick={() => onReveal(f.path)}>
                      Reveal
                    </button>
                  </span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

function DuplicatesBlock({
  scan,
  onOpen,
  onReveal,
}: {
  scan: DuplicateScan;
  onOpen: (path: string) => void;
  onReveal: (path: string) => void;
}) {
  return (
    <div className="storage-block">
      <h3>Duplicates</h3>
      <p className="storage-summary">
        <StateBadge s={scan} />
      </p>
      <Metrics
        items={[
          [formatCount(scan.groups.length), "groups"],
          [formatBytes(scan.redundantBytes), "redundant"],
          [formatCount(scan.scannedFiles), "files scanned"],
          [formatDuration(scan.durationMs), "duration"],
        ]}
      />
      {scan.changed > 0 && (
        <p className="feedback" role="status">
          {formatCount(scan.changed)} file(s) changed during hashing and were excluded.
        </p>
      )}
      {scan.groups.length === 0 ? (
        <p className="status">No exact duplicates found.</p>
      ) : (
        <ol className="dup-groups">
          {scan.groups.map((g, i) => (
            <li key={`${g.size}-${i}`} className="dup-group">
              <div className="dup-head">
                <strong>
                  {formatCount(g.files.length)} copies × {formatBytes(g.size)}
                </strong>{" "}
                · {formatBytes(g.redundantBytes)} redundant
              </div>
              <ul>
                {g.files.map((f) => (
                  <li key={f.path}>
                    <span className="dup-path" title={f.path}>
                      {f.path}
                    </span>
                    <span className="dup-meta">{when(f.modifiedMs)}</span>
                    <span className="row-actions">
                      <button type="button" onClick={() => onOpen(f.path)}>
                        Open
                      </button>
                      <button type="button" onClick={() => onReveal(f.path)}>
                        Reveal
                      </button>
                    </span>
                  </li>
                ))}
              </ul>
            </li>
          ))}
        </ol>
      )}
    </div>
  );
}

const DEFAULT_SORTS: Record<SortKey, "asc" | "desc"> = {
  size: "desc",
  name: "asc",
  modified: "desc",
};

export function StoragePanel({
  root,
  onClose,
  onReveal,
}: {
  root: string;
  onClose: () => void;
  onReveal: (path: string) => void;
}) {
  const s = useStorage(root);
  const [sort, setSort] = useState<Sort>({ key: "size", dir: "desc" });
  const [actionError, setActionError] = useState("");

  function open(path: string) {
    openFile(path)
      .then(() => setActionError(""))
      .catch((e) => setActionError(String(e)));
  }

  function changeSort(key: SortKey) {
    setSort((cur) =>
      cur.key === key
        ? { key, dir: cur.dir === "asc" ? "desc" : "asc" }
        : { key, dir: DEFAULT_SORTS[key] },
    );
  }

  const busy = s.active !== null;

  return (
    <section className="storage-panel" aria-label="Storage intelligence">
      <header className="storage-head">
        <div>
          <h2>Storage</h2>
          <p className="storage-root" title={root}>
            {root || "No folder open"}
          </p>
        </div>
        <button type="button" className="btn" onClick={onClose}>
          Close
        </button>
      </header>
      {root && (
        <>
          <div className="storage-actions">
            <button type="button" className="btn" onClick={() => s.start("analysis")} disabled={busy}>
              Analyze Storage
            </button>
            <label className="storage-threshold">
              Threshold
              <input
                type="number"
                min={1}
                max={1048576}
                value={s.thresholdMb}
                disabled={busy}
                onChange={(e) =>
                  s.setThresholdMb(Math.max(1, Math.min(1048576, Number(e.target.value) || 1)))
                }
              />
              MB
            </label>
            <button type="button" className="btn" onClick={() => s.start("large")} disabled={busy}>
              Large Files
            </button>
            <button
              type="button"
              className="btn"
              onClick={() => s.start("duplicates")}
              disabled={busy}
            >
              Find Duplicates
            </button>
            {busy && (
              <button type="button" className="btn btn-danger" onClick={s.cancel}>
                Cancel
              </button>
            )}
          </div>
          {busy && (
            <p className="feedback" role="status">
              {s.progress
                ? `Scanning… ${formatCount(s.progress.files)} files, ${formatCount(s.progress.dirs)} folders`
                : "Scanning…"}
            </p>
          )}
          {actionError && (
            <p className="feedback error" role="alert">
              {actionError}
            </p>
          )}
          {s.analysis.phase === "error" && (
            <p className="feedback error" role="alert">
              {s.analysis.message}
            </p>
          )}
          {s.large.phase === "error" && (
            <p className="feedback error" role="alert">
              {s.large.message}
            </p>
          )}
          {s.duplicates.phase === "error" && (
            <p className="feedback error" role="alert">
              {s.duplicates.message}
            </p>
          )}
          {s.analysis.phase === "done" && <AnalysisBlock a={s.analysis.data} />}
          {s.large.phase === "done" && (
            <LargeBlock
              scan={s.large.data}
              sort={sort}
              onSort={changeSort}
              onOpen={open}
              onReveal={onReveal}
            />
          )}
          {s.duplicates.phase === "done" && (
            <DuplicatesBlock scan={s.duplicates.data} onOpen={open} onReveal={onReveal} />
          )}
        </>
      )}
    </section>
  );
}
