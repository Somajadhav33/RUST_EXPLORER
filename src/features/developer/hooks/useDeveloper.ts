import { useCallback, useEffect, useState } from "react";
import {
  detectProjectTypes,
  detectRepository,
  gitStatus,
  openInEditor,
  openInTerminal,
} from "../services/developer";
import type { GitStatus, RepositoryDetection } from "../services/developer";

interface DeveloperState {
  loading: boolean;
  repo: RepositoryDetection | null;
  git: GitStatus | null;
  types: string[];
  error: string | null;
}

const IDLE: DeveloperState = { loading: false, repo: null, git: null, types: [], error: null };

function message(e: unknown): string {
  return e instanceof Error ? e.message : String(e);
}

export function useDeveloper(path: string) {
  const [state, setState] = useState<DeveloperState>(IDLE);
  const [refresh, setRefresh] = useState(0);
  const [acting, setActing] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);

  // one shot per navigation/refresh; the stale flag stops superseded
  // responses from replacing data for a newly selected directory
  useEffect(() => {
    if (!path) {
      setState(IDLE);
      return;
    }
    let stale = false;
    setState((s) => ({ ...s, loading: true, error: null }));
    (async () => {
      try {
        const [repo, types] = await Promise.all([detectRepository(path), detectProjectTypes(path)]);
        const git = repo.root ? await gitStatus(repo.root) : null;
        if (stale) return;
        setState({ loading: false, repo, git, types, error: null });
      } catch (e) {
        if (stale) return;
        setState({ loading: false, repo: null, git: null, types: [], error: message(e) });
      }
    })();
    return () => {
      stale = true;
    };
  }, [path, refresh]);

  const reload = useCallback(() => setRefresh((n) => n + 1), []);

  const run = useCallback(
    async (launch: (p: string) => Promise<void>) => {
      if (!path) return;
      setActionError(null);
      setActing(true);
      try {
        await launch(path);
      } catch (e) {
        setActionError(message(e));
      } finally {
        setActing(false);
      }
    },
    [path],
  );

  const openTerminal = useCallback(() => run(openInTerminal), [run]);
  const openEditor = useCallback(() => run(openInEditor), [run]);

  return { ...state, acting, actionError, reload, openTerminal, openEditor };
}
