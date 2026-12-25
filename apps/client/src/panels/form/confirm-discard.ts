/**
 * Whether a form may close: at once when closing loses nothing, or else once the founder agrees.
 */
export const confirmDiscard = (unsaved: boolean) =>
  !unsaved || window.confirm("Close without saving? What this form holds will be lost.");
