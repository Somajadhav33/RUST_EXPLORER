import type { ReactNode } from "react";
import { Breadcrumbs } from "../../features/explorer/components/Breadcrumbs";
import { Sidebar } from "./Sidebar";

export function AppShell({
  home,
  currentPath,
  onNavigate,
  bookmarks,
  bookmarkUnavailable,
  onAddBookmark,
  onRemoveBookmark,
  recents,
  recentsUnavailable,
  onClearRecents,
  onOpenStorage,
  children,
}: {
  home: string;
  currentPath: string;
  onNavigate: (path: string) => void;
  bookmarks: string[];
  bookmarkUnavailable: Set<string>;
  onAddBookmark: () => void;
  onRemoveBookmark: (path: string) => void;
  recents: string[];
  recentsUnavailable: Set<string>;
  onClearRecents: () => void;
  onOpenStorage: () => void;
  children: ReactNode;
}) {
  return (
    <div className="shell">
      <header className="shell-header">
        <span className="brand">Rust Explorer</span>
        <Breadcrumbs path={currentPath} onNavigate={onNavigate} />
      </header>
      <div className="shell-body">
        <Sidebar
          home={home}
          onNavigate={onNavigate}
          currentPath={currentPath}
          bookmarks={bookmarks}
          bookmarkUnavailable={bookmarkUnavailable}
          onAddBookmark={onAddBookmark}
          onRemoveBookmark={onRemoveBookmark}
          recents={recents}
          recentsUnavailable={recentsUnavailable}
          onClearRecents={onClearRecents}
          onOpenStorage={onOpenStorage}
        />
        <main className="content">{children}</main>
      </div>
    </div>
  );
}
