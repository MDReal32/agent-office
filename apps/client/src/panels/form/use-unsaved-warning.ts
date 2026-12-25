import { useEffect } from "react";

import { unsavedForms } from "./unsaved-forms";

/**
 * Has the browser ask before the page is closed or loaded again while a form holds unsaved changes, and
 * marks them for whatever else would lose them, such as signing out.
 */
export const useUnsavedWarning = (unsaved: boolean) => {
  useEffect(() => {
    if (!unsaved) {
      return;
    }
    const warn = (event: BeforeUnloadEvent) => event.preventDefault();
    const mark = Symbol();
    unsavedForms.add(mark);
    window.addEventListener("beforeunload", warn);
    return () => {
      unsavedForms.delete(mark);
      window.removeEventListener("beforeunload", warn);
    };
  }, [unsaved]);
};
