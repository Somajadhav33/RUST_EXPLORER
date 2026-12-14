import type { TabState } from "../types/tab";

function basename(p: string): string {
  const i = p.lastIndexOf("/");
  return i >= 0 ? p.slice(i + 1) : p;
}

function parentName(p: string): string {
  const i = p.lastIndexOf("/");
  const parent = i > 0 ? p.slice(0, i) : "/";
  return basename(parent) || "/";
}

export function TabStrip({
  tabs,
  activeId,
  onActivate,
  onClose,
  onNew,
}: {
  tabs: TabState[];
  activeId: string;
  onActivate: (id: string) => void;
  onClose: (id: string) => void;
  onNew: () => void;
}) {
  const bases = tabs.map((t) => basename(t.path) || t.path);
  return (
    <div className="tab-strip" role="tablist" aria-label="Directory tabs">
      {tabs.map((tab, i) => {
        const base = bases[i];
        const duplicate = bases.filter((b) => b === base).length > 1;
        return (
          <div key={tab.id} className={tab.id === activeId ? "tab active" : "tab"}>
            <button
              type="button"
              role="tab"
              aria-selected={tab.id === activeId}
              className="tab-title"
              title={tab.path}
              onClick={() => onActivate(tab.id)}
            >
              {duplicate ? `${base} — ${parentName(tab.path)}` : base}
            </button>
            <button
              type="button"
              className="tab-close"
              aria-label={`Close ${base}`}
              title={`Close ${base}`}
              onClick={() => onClose(tab.id)}
            >
              ×
            </button>
          </div>
        );
      })}
      <button
        type="button"
        className="tab-new"
        aria-label="New tab"
        title="New tab (Ctrl+T)"
        onClick={onNew}
      >
        +
      </button>
    </div>
  );
}
