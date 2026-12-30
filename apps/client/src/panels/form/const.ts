export const FIELD_CLASS =
  "w-full rounded-lg border border-white/10 bg-neutral-800 px-2 py-1 text-sm text-neutral-100 focus:border-sky-500 focus:outline-none";

/** Safari on a phone adds the padding of its own time field to the width, which then runs out of its card. */
export const TIME_FIELD_CLASS = `${FIELD_CLASS} min-w-0 appearance-none py-2`;

export const LABEL_CLASS = "flex flex-col gap-1 text-xs text-neutral-400";

export const BUTTON_CLASS = "rounded-lg px-2 py-1 text-xs text-neutral-300 hover:bg-white/10 hover:text-neutral-100";

export const PRIMARY_BUTTON_CLASS =
  "rounded-lg bg-sky-600 px-3 py-1 text-xs font-medium text-white hover:bg-sky-500 disabled:opacity-50";
