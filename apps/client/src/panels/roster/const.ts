import type { Person, RosterAgent } from "@agent-office/api";

export const DOCK_OPEN_WIDTH_CLASS = "w-[min(26rem,calc(100vw-2rem))]";

/**
 * Wide enough for the agent form with Claude's chat beside it.
 */
export const DOCK_WIDE_WIDTH_CLASS = "w-[min(50rem,calc(100vw-2rem))]";

/**
 * The card widens and grows down from its icon in the same time, and its contents fade in only once it
 * has room, but leave at once when it closes. Hidden, they take no clicks or focus.
 */
export const DOCK_SIZE_TRANSITION_CLASS = "duration-300 ease-out motion-reduce:transition-none";

export const DOCK_CONTENT_SHOWN_CLASS = "visible opacity-100 delay-200 duration-200";

export const DOCK_CONTENT_HIDDEN_CLASS = "invisible opacity-0 duration-100";

export const FIELD_CLASS =
  "w-full rounded-lg border border-white/10 bg-neutral-800 px-2 py-1 text-sm text-neutral-100 focus:border-sky-500 focus:outline-none";

/**
 * What the browser adds to its own message when an id doesn't match `ROSTER_ID_PATTERN`.
 */
export const ROSTER_ID_FORMAT = "Lowercase words and digits joined by single hyphens, such as frontend-programmer.";

export const LABEL_CLASS = "flex flex-col gap-1 text-xs text-neutral-400";

export const BUTTON_CLASS = "rounded-lg px-2 py-1 text-xs text-neutral-300 hover:bg-white/10 hover:text-neutral-100";

export const PRIMARY_BUTTON_CLASS =
  "rounded-lg bg-sky-600 px-3 py-1 text-xs font-medium text-white hover:bg-sky-500 disabled:opacity-50";

export const DEFAULT_PERSON: Person = {
  name: "",
  gender: "female",
  look: {
    skin: "#d8a47f",
    hair: "short",
    hairColor: "#2b1b12",
    top: "#2563eb",
    bottom: "#334155",
    glasses: false,
    beard: false
  }
};

export const NEW_AGENT: RosterAgent = {
  id: "",
  description: "",
  department: null,
  model: null,
  backupModel: null,
  effort: null,
  tools: [],
  person: DEFAULT_PERSON,
  instructions: ""
};

export const LOOK_COLORS = [
  ["skin", "Skin"],
  ["hairColor", "Hair"],
  ["top", "Top"],
  ["bottom", "Bottom"]
] as const;
