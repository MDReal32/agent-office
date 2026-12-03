import type { Person, RosterAgent } from "@agent-office/api";

/**
 * The editor and its icon share the top right corner: the editor grows out of the icon when it opens and
 * shrinks back into it when it closes, and whichever is away is invisible so it takes no clicks.
 */
export const DOCK_SHOWN_CLASS = "visible scale-100 opacity-100";

export const DOCK_AWAY_CLASS = "invisible scale-0 opacity-0";

export const DOCK_TRANSITION_CLASS =
  "origin-top-right transition-[transform,opacity,visibility] duration-300 ease-out motion-reduce:transition-none";

export const FIELD_CLASS =
  "w-full rounded-lg border border-white/10 bg-neutral-800 px-2 py-1 text-sm text-neutral-100 focus:border-sky-500 focus:outline-none";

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
