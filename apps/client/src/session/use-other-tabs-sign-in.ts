import { useEffect } from "react";

import { SESSION_KEY } from "./const";
import { readOfficeSession } from "./read-office-session";
import type { StoredSession } from "./types/stored-session";

/**
 * Tells when another tab signed in or out. The browser sends a storage event only to the other tabs, and
 * one without a key when everything stored was cleared.
 */
export const useOtherTabsSignIn = (onChanged: (session: StoredSession | null) => void) => {
  useEffect(() => {
    const tell = (event: StorageEvent) => {
      if (event.key === SESSION_KEY || event.key === null) {
        onChanged(readOfficeSession());
      }
    };
    window.addEventListener("storage", tell);

    return () => window.removeEventListener("storage", tell);
  }, [onChanged]);
};
