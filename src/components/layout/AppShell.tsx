import type { ReactNode } from "react";
import { Breadcrumbs } from "../../features/explorer/components/Breadcrumbs";
import { Sidebar } from "./Sidebar";

export function AppShell({
  home,
  currentPath,
  onNavigate,
  children,
}: {
  home: string;
  currentPath: string;
  onNavigate: (path: string) => void;
  children: ReactNode;
}) {
  return (
    <div className="shell">
      <header className="shell-header">
        <span className="brand">Rust Explorer</span>
        <Breadcrumbs path={currentPath} onNavigate={onNavigate} />
      </header>
      <div className="shell-body">
        <Sidebar home={home} onNavigate={onNavigate} />
        <main className="content">{children}</main>
      </div>
    </div>
  );
}
