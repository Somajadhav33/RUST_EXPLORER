import { useEffect, useState } from "react";
import { AppShell } from "./components/layout/AppShell";
import { EmptyDirectory } from "./features/explorer/components/EmptyDirectory";
import { FileList } from "./features/explorer/components/FileList";
import { useDirectory } from "./features/explorer/hooks/useDirectory";
import { openFile } from "./features/explorer/services/explorer";
import type { FileEntry } from "./features/explorer/types/file";
import "./App.css";

function App() {
  const { home, path, entries, status, error, load } = useDirectory();
  const [openError, setOpenError] = useState("");

  useEffect(() => {
    setOpenError("");
  }, [path]);

  function open(entry: FileEntry) {
    if (entry.isDirectory) {
      load(entry.path);
      return;
    }
    openFile(entry.path)
      .then(() => setOpenError(""))
      .catch((e) => setOpenError(String(e)));
  }

  return (
    <AppShell home={home} currentPath={path} onNavigate={load}>
      {status === "loading" && <p className="status">Loading…</p>}
      {status === "error" && (
        <p className="status error" role="alert">
          {error}
        </p>
      )}
      {status === "ok" && openError && (
        <p className="status error" role="alert">
          {openError}
        </p>
      )}
      {status === "ok" &&
        (entries.length === 0 ? <EmptyDirectory /> : <FileList entries={entries} onOpen={open} />)}
    </AppShell>
  );
}

export default App;
