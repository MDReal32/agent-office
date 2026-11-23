import { useCallback, useMemo, useState } from "react";

import { AdminSessionKeeper } from "../session/admin-session-keeper";
import { readAdminSession } from "../session/read-admin-session";
import { SignInForm } from "../session/SignInForm";
import { saveAdminSession } from "../session/save-admin-session";
import type { AdminSession } from "../session/types/admin-session";
import { OfficePage } from "./OfficePage";

/**
 * The keeper is made once per sign-in. It renews its own tokens without touching `session`, so a
 * renewal never remounts the office.
 */
export const App = () => {
  const [session, setSession] = useState(readAdminSession);
  const [notice, setNotice] = useState<string | null>(null);

  const end = useCallback((reason: string | null) => {
    setNotice(reason);
    setSession(null);
  }, []);
  const keeper = useMemo(() => (session ? new AdminSessionKeeper(session, end) : null), [session, end]);

  const enter = (signedIn: AdminSession) => {
    saveAdminSession(signedIn);
    setNotice(null);
    setSession(signedIn);
  };

  return keeper ? <OfficePage keeper={keeper} /> : <SignInForm notice={notice} onSignedIn={enter} />;
};
