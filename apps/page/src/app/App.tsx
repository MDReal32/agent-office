import { useCallback, useMemo, useState } from "react";

import { readOfficeSession } from "../session/read-office-session";
import { SignInForm } from "../session/SignInForm";
import { saveOfficeSession } from "../session/save-office-session";
import { OfficeSessionKeeper } from "../session/session-keeper";
import type { StoredSession } from "../session/types/stored-session";
import { useGithubCallback } from "../session/use-github-callback";
import { OfficePage } from "./OfficePage";

/**
 * The keeper is made once per sign-in, so nothing that happens to the page later remounts the office.
 */
export const App = () => {
  const [session, setSession] = useState(readOfficeSession);
  const [notice, setNotice] = useState<string | null>(null);

  const end = useCallback((reason: string | null) => {
    setNotice(reason);
    setSession(null);
  }, []);
  const keeper = useMemo(() => (session ? new OfficeSessionKeeper(session, end) : null), [session, end]);

  const enter = useCallback((signedIn: StoredSession) => {
    saveOfficeSession(signedIn);
    setNotice(null);
    setSession(signedIn);
  }, []);
  const exchanging = useGithubCallback(enter, setNotice);

  if (exchanging) {
    return (
      <main className="flex h-full items-center justify-center p-4">
        <p className="text-sm text-slate-400">Signing in with GitHub…</p>
      </main>
    );
  }

  return keeper ? <OfficePage keeper={keeper} /> : <SignInForm notice={notice} onSignedIn={enter} />;
};
