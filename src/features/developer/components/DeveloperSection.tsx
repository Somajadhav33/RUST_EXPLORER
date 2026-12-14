import { useDeveloper } from "../hooks/useDeveloper";
import type { GitStatus } from "../services/developer";

function shorten(root: string, home: string): string {
  if (home && root === home) return "~";
  if (home && root.startsWith(`${home}/`)) return `~${root.slice(home.length)}`;
  return root;
}

function gitSummary(git: GitStatus) {
  if (!git.available) return git.error ? `Git unavailable: ${git.error}` : "Git unavailable";
  if (git.error) return `Status unavailable: ${git.error}`;
  const head = git.detached ? `detached @ ${git.oid ?? "?"}` : (git.branch ?? "(unknown branch)");
  const counts = git.clean
    ? "clean"
    : [
        git.staged > 0 ? `staged ${git.staged}` : "",
        git.modified > 0 ? `modified ${git.modified}` : "",
        git.untracked > 0 ? `untracked ${git.untracked}` : "",
      ]
        .filter(Boolean)
        .join(" · ");
  return (
    <>
      <strong className="dev-branch">{head}</strong> · {counts}
    </>
  );
}

export function DeveloperSection({ path, home }: { path: string; home: string }) {
  const dev = useDeveloper(path);
  const hasPath = path !== "";
  const initialLoading = dev.loading && dev.repo === null && dev.types.length === 0 && !dev.error;

  return (
    <section className="dev-section" aria-label="Developer information">
      <h2>
        Developer
        <button
          type="button"
          className="sidebar-action"
          onClick={dev.reload}
          disabled={!hasPath || dev.loading}
          title="Refresh developer information"
        >
          ⟳
        </button>
      </h2>
      {!hasPath ? (
        <p className="dev-muted">No folder open</p>
      ) : dev.error ? (
        <p className="dev-error" role="alert">
          {dev.error}
        </p>
      ) : initialLoading ? (
        <p className="dev-muted">Checking…</p>
      ) : (
        <>
          {dev.repo?.root ? (
            <p className="dev-path" title={dev.repo.root}>
              {shorten(dev.repo.root, home)}
            </p>
          ) : (
            <p className="dev-muted">Not a Git repository</p>
          )}
          {dev.repo?.root && dev.git && <p className="dev-line">{gitSummary(dev.git)}</p>}
          {dev.types.length > 0 && (
            <p className="dev-types">
              {dev.types.map((t) => (
                <span key={t} className="badge">
                  {t}
                </span>
              ))}
            </p>
          )}
        </>
      )}
      <div className="dev-actions">
        <button
          type="button"
          className="btn"
          onClick={dev.openTerminal}
          disabled={!hasPath || dev.acting}
          title={`Open ${path} in a terminal`}
        >
          Open Terminal
        </button>
        <button
          type="button"
          className="btn"
          onClick={dev.openEditor}
          disabled={!hasPath || dev.acting}
          title={`Open ${path} in an editor`}
        >
          Open Editor
        </button>
      </div>
      {dev.actionError && (
        <p className="dev-error" role="alert">
          {dev.actionError}
        </p>
      )}
    </section>
  );
}
