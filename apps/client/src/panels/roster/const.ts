import type { Person, RosterAgent } from "@agent-office/api";

/**
 * What the browser adds to its own message when an id doesn't match `ROSTER_ID_PATTERN`.
 */
export const ROSTER_ID_FORMAT = "Lowercase words and digits joined by single hyphens, such as frontend-programmer.";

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
