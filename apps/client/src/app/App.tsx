import { useCallback, useMemo, useState } from "react";

import { unsavedForms } from "../panels/form/unsaved-forms";
import { SIGNED_OUT_ELSEWHERE_MESSAGE } from "../session/const";
import { readOfficeSession } from "../session/read-office-session";
import { SignInForm } from "../session/SignInForm";
import { SignInNotice } from "../session/SignInNotice";
import { saveOfficeSession } from "../session/save-office-session";
import { OfficeSessionKeeper } from "../session/session-keeper";
import type { StoredSession } from "../session/types/stored-session";
import { useGithubCallback } from "../session/use-github-callback";
import { useOtherTabsSignIn } from "../session/use-other-tabs-sign-in";
import { SignedInPage } from "./SignedInPage";

/**
 * The keeper is made once per sign-in, so nothing that happens to the page later remounts the office. A
 * sign-in that ends while something typed isn't saved leaves the office on the page until the founder
 * has copied it.
 */
export const App = () => {
  const [session, setSession] = useState(readOfficeSession);
  const [notice, setNotice] = useState<string | null>(null);
  const [endedReason, setEndedReason] = useState<string | null>(null);

  const end = useCallback((reason: string | null) => {
    if (reason && unsavedForms.size > 0) {
      setEndedReason(reason);
      return;
    }
    setNotice(reason);
    setEndedReason(null);
    setSession(readOfficeSession());
  }, []);
  const keeper = useMemo(() => (session ? new OfficeSessionKeeper(session, end) : null), [session, end]);

  const enter = useCallback((signedIn: StoredSession) => {
    saveOfficeSession(signedIn);
    setNotice(null);
    setSession(signedIn);
  }, []);
  const followOtherTabs = useCallback(
    (signedIn: StoredSession | null) =>
      signedIn ? setSession(current => current ?? signedIn) : end(SIGNED_OUT_ELSEWHERE_MESSAGE),
    [end]
  );
  useOtherTabsSignIn(followOtherTabs);
  const exchanging = useGithubCallback(enter, setNotice);

  if (exchanging) {
    return (
      <main className="flex h-full items-center justify-center p-4">
        <p className="text-sm text-slate-400">Signing in with GitHub…</p>
      </main>
    );
  }

  if (!keeper) {
    return <SignInForm notice={notice} />;
  }

  return (
    <div className="flex h-full flex-col">
      {endedReason && <SignInNotice reason={endedReason} onLeave={() => end(null)} />}
      <SignedInPage keeper={keeper} />
    </div>
  );
};
