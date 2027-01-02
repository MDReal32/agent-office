import { useCallback, useEffect, useState } from "react";

/**
 * The path of the page that is open, kept in the browser's history so that its back button works.
 */
export const usePagePath = () => {
  const [path, setPath] = useState(window.location.pathname);

  useEffect(() => {
    const follow = () => setPath(window.location.pathname);
    window.addEventListener("popstate", follow);
    return () => window.removeEventListener("popstate", follow);
  }, []);

  const open = useCallback((next: string) => {
    window.history.pushState(null, "", next);
    setPath(next);
  }, []);

  return { path, open };
};
