function parentPath(path: string): string | null {
  const parts = path.split("/").filter(Boolean);
  if (parts.length === 0) return null;
  return "/" + parts.slice(0, -1).join("/");
}

export function Breadcrumbs({
  path,
  onNavigate,
}: {
  path: string;
  onNavigate: (path: string) => void;
}) {
  if (!path) return <span className="current-path">…</span>;

  const parts = path.split("/").filter(Boolean);
  const crumbs = parts.map((label, i) => ({
    label,
    path: "/" + parts.slice(0, i + 1).join("/"),
  }));
  const parent = parentPath(path);

  // ponytail: splits on "/" only, so Windows "C:\..." paths would render wrong.
  // Upgrade: use @tauri-apps/api path primitives if Windows support is added.
  return (
    <nav className="breadcrumbs" aria-label="Path">
      <button
        type="button"
        className="parent"
        onClick={() => parent && onNavigate(parent)}
        disabled={parent === null}
        title={parent ?? "Already at root"}
        aria-label="Parent directory"
      >
        ↑
      </button>
      <button type="button" onClick={() => onNavigate("/")}>
        /
      </button>
      {crumbs.map((crumb, i) => (
        <span key={crumb.path}>
          {i > 0 && <span className="sep">/</span>}
          <button
            type="button"
            className={i === crumbs.length - 1 ? "current" : undefined}
            aria-current={i === crumbs.length - 1 ? "page" : undefined}
            onClick={() => onNavigate(crumb.path)}
          >
            {crumb.label}
          </button>
        </span>
      ))}
    </nav>
  );
}
