import { DeveloperSection } from "../../features/developer/components/DeveloperSection";

const PLACES = ["Desktop", "Documents", "Downloads", "Pictures", "Music", "Videos"];

function basename(p: string): string {
  const i = p.lastIndexOf("/");
  return i >= 0 ? p.slice(i + 1) : p;
}

export function Sidebar({
  home,
  onNavigate,
  currentPath,
  bookmarks,
  bookmarkUnavailable,
  onAddBookmark,
  onRemoveBookmark,
  recents,
  recentsUnavailable,
  onClearRecents,
  onOpenStorage,
}: {
  home: string;
  onNavigate: (path: string) => void;
  currentPath: string;
  bookmarks: string[];
  bookmarkUnavailable: Set<string>;
  onAddBookmark: () => void;
  onRemoveBookmark: (path: string) => void;
  recents: string[];
  recentsUnavailable: Set<string>;
  onClearRecents: () => void;
  onOpenStorage: () => void;
}) {
  const canAdd = currentPath !== "" && !bookmarks.includes(currentPath);
  const linkClass = (p: string) => (p === currentPath ? "sidebar-link current" : "sidebar-link");
  const current = (p: string) => (p === currentPath ? ("page" as const) : undefined);
  return (
    <nav className="sidebar" aria-label="Places and bookmarks">
      {home && (
        <>
          <h2>Places</h2>
          <ul>
            <li>
              <button type="button" className={linkClass(home)} aria-current={current(home)} onClick={() => onNavigate(home)}>
                Home
              </button>
            </li>
            {PLACES.map((place) => {
              const p = `${home}/${place}`;
              return (
                <li key={place}>
                  <button type="button" className={linkClass(p)} aria-current={current(p)} onClick={() => onNavigate(p)}>
                    {place}
                  </button>
                </li>
              );
            })}
          </ul>
        </>
      )}
      <h2>
        Bookmarks{" "}
        <button
          type="button"
          className="sidebar-action"
          disabled={!canAdd}
          onClick={onAddBookmark}
          title={canAdd ? `Bookmark ${currentPath}` : "Current folder already bookmarked"}
        >
          +
        </button>
      </h2>
      <ul>
        {bookmarks.length === 0 && <li className="sidebar-empty">No bookmarks yet</li>}
        {bookmarks.map((b) => {
          const isUnavailable = bookmarkUnavailable.has(b);
          return (
            <li key={b} className={isUnavailable ? "unavailable" : undefined}>
              <button
                type="button"
                className={linkClass(b)}
                aria-current={current(b)}
                title={isUnavailable ? `Unavailable: ${b}` : b}
                onClick={() => onNavigate(b)}
              >
                {basename(b)}
              </button>
              <button
                type="button"
                className="sidebar-remove"
                aria-label={`Remove bookmark ${basename(b)}`}
                title={`Remove bookmark ${basename(b)}`}
                onClick={() => onRemoveBookmark(b)}
              >
                ×
              </button>
            </li>
          );
        })}
      </ul>
      <h2>
        Recent{" "}
        <button
          type="button"
          className="sidebar-action"
          disabled={recents.length === 0}
          onClick={onClearRecents}
          title="Clear history"
        >
          Clear
        </button>
      </h2>
      <ul>
        {recents.length === 0 && <li className="sidebar-empty">No history yet</li>}
        {recents.map((r) => {
          const isUnavailable = recentsUnavailable.has(r);
          return (
            <li key={r} className={isUnavailable ? "unavailable" : undefined}>
              <button
                type="button"
                className="sidebar-link"
                title={isUnavailable ? `Unavailable: ${r}` : r}
                onClick={() => onNavigate(r)}
              >
                {basename(r)}
              </button>
            </li>
          );
        })}
      </ul>
      <h2>Storage</h2>
      <ul>
        <li>
          <button
            type="button"
            className="sidebar-link"
            onClick={onOpenStorage}
            title="Analyze the current folder"
          >
            Analyze storage…
          </button>
        </li>
      </ul>
      <DeveloperSection path={currentPath} home={home} />
    </nav>
  );
}
