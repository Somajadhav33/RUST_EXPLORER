import type { FilterState, KindFilter } from "../filter";

const KINDS: { value: KindFilter; label: string }[] = [
  { value: "all", label: "All" },
  { value: "folders", label: "Folders" },
  { value: "files", label: "Files" },
];

export function FilterBar({
  filter,
  extensions,
  onChange,
  onReset,
}: {
  filter: FilterState;
  extensions: string[];
  onChange: (next: FilterState) => void;
  onReset: () => void;
}) {
  const active = filter.kind !== "all" || filter.ext !== "" || filter.hidden;
  return (
    <div className="filter-bar" role="group" aria-label="Filters">
      {KINDS.map(({ value, label }) => (
        <button
          key={value}
          type="button"
          className={filter.kind === value ? "active" : ""}
          aria-pressed={filter.kind === value}
          onClick={() =>
            onChange({ ...filter, kind: value, ext: value === "folders" ? "" : filter.ext })
          }
        >
          {label}
        </button>
      ))}
      <select
        className="filter-select"
        value={filter.ext}
        disabled={filter.kind === "folders"}
        onChange={(e) => onChange({ ...filter, ext: e.target.value })}
        aria-label="File type"
      >
        <option value="">All types</option>
        {extensions.map((ext) => (
          <option key={ext} value={ext}>
            {ext.toUpperCase()}
          </option>
        ))}
      </select>
      <button
        type="button"
        className={filter.hidden ? "active" : ""}
        aria-pressed={filter.hidden}
        onClick={() => onChange({ ...filter, hidden: !filter.hidden })}
      >
        Hidden
      </button>
      {active && (
        <button type="button" onClick={onReset}>
          Reset
        </button>
      )}
    </div>
  );
}
