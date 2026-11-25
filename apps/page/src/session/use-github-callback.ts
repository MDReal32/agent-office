import { GITHUB_CALLBACK_PATH } from "@example-org/office-api";
import { useEffect, useRef, useState } from "react";

import { describeError } from "../connection/describe-error";
import { completeGithubSignIn } from "./complete-github-sign-in";
import type { StoredSession } from "./types/stored-session";

/**
 * Finishes a sign-in when GitHub has sent the browser back to the callback path. The exchange runs
 * once, guarded by a ref, because the office accepts a state once and React StrictMode runs effects
 * twice in development.
 */
export const useGithubCallback = (onSignedIn: (session: StoredSession) => void, onFailed: (reason: string) => void) => {
  const [exchanging, setExchanging] = useState(() => window.location.pathname === GITHUB_CALLBACK_PATH);
  const started = useRef(false);

  useEffect(() => {
    if (window.location.pathname !== GITHUB_CALLBACK_PATH || started.current) {
      return;
    }
    started.current = true;

    completeGithubSignIn(window.location.search)
      .then(onSignedIn, error => onFailed(describeError(error)))
      .finally(() => {
        window.history.replaceState(null, "", "/");
        setExchanging(false);
      });
  }, [onSignedIn, onFailed]);

  return exchanging;
};
