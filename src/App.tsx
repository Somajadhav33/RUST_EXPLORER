import { AppShell } from "./components/layout/AppShell";
import { EmptyDirectory } from "./features/explorer/components/EmptyDirectory";
import { FileList } from "./features/explorer/components/FileList";
import { useDirectory } from "./features/explorer/hooks/useDirectory";
import type { FileEntry } from "./features/explorer/types/file";
import "./App.css";

function App() {
  const { home, path, entries, status, error, load } = useDirectory();

  function open(entry: FileEntry) {
    // opening files with the default app arrives in step 5
    if (entry.isDirectory) load(entry.path);
  }

  return (
    <AppShell home={home} currentPath={path} onNavigate={load}>
      {status === "loading" && <p className="status">Loading…</p>}
      {status === "error" && (
        <p className="status error" role="alert">
          {error}
        </p>
      )}
      {status === "ok" &&
        (entries.length === 0 ? <EmptyDirectory /> : <FileList entries={entries} onOpen={open} />)}
    </AppShell>
  );
}

export default App;
