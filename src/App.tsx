import { AppShell } from "./components/layout/AppShell";
import { EmptyDirectory } from "./features/explorer/components/EmptyDirectory";
import { FileList } from "./features/explorer/components/FileList";
import { useDirectory } from "./features/explorer/hooks/useDirectory";
import "./App.css";

function App() {
  const { home, path, entries, status, error, load } = useDirectory();

  return (
    <AppShell home={home} currentPath={path} onNavigate={load}>
      {status === "loading" && <p className="status">Loading…</p>}
      {status === "error" && (
        <p className="status error" role="alert">
          {error}
        </p>
      )}
      {status === "ok" &&
        (entries.length === 0 ? <EmptyDirectory /> : <FileList entries={entries} />)}
    </AppShell>
  );
}

export default App;
