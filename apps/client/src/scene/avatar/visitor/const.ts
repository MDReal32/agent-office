import { GENDER, HAIR_STYLE } from "@agent-office/api";

import type { VisitorFigure } from "./types/visitor-figure";

/**
 * Claude Code's own agents, which come to the lobby most often, each drawn as one fixed figure so
 * they are told apart at a glance.
 */
export const BUILT_IN_VISITORS: ReadonlyMap<string, VisitorFigure> = new Map<string, VisitorFigure>([
  [
    "claude",
    {
      gender: "female",
      look: {
        skin: "#e0ac84",
        hair: "long",
        hairColor: "#8a4b2a",
        top: "#c2410c",
        bottom: "#44403c",
        glasses: false,
        beard: false
      }
    }
  ],
  [
    "Explore",
    {
      gender: "male",
      look: {
        skin: "#c98e64",
        hair: "short",
        hairColor: "#2b1a12",
        top: "#65a30d",
        bottom: "#57534e",
        glasses: false,
        beard: true
      }
    }
  ],
  [
    "general-purpose",
    {
      gender: "male",
      look: {
        skin: "#f1c7a5",
        hair: "curly",
        hairColor: "#a8743f",
        top: "#0284c7",
        bottom: "#1e293b",
        glasses: false,
        beard: false
      }
    }
  ],
  [
    "Plan",
    {
      gender: "female",
      look: {
        skin: "#a86f4c",
        hair: "ponytail",
        hairColor: "#1c1410",
        top: "#9333ea",
        bottom: "#27272a",
        glasses: true,
        beard: false
      }
    }
  ],
  [
    "claude-code-guide",
    {
      gender: "male",
      look: {
        skin: "#d39a72",
        hair: "bald",
        hairColor: "#1c1410",
        top: "#0d9488",
        bottom: "#334155",
        glasses: true,
        beard: true
      }
    }
  ],
  [
    "statusline-setup",
    {
      gender: "female",
      look: {
        skin: "#8d5a3b",
        hair: "bun",
        hairColor: "#1c1410",
        top: "#e11d48",
        bottom: "#3f3f46",
        glasses: false,
        beard: false
      }
    }
  ]
]);

/**
 * The parts any other visitor, such as a plugin's agent, is put together from. Its name picks one of
 * each, so it looks the same on every visit and two visitors rarely look alike.
 */
export const VISITOR_PARTS = {
  genders: [GENDER.female, GENDER.male],
  skins: ["#f1c7a5", "#e0ac84", "#d39a72", "#c98e64", "#a86f4c", "#8d5a3b"],
  hair: {
    female: [HAIR_STYLE.long, HAIR_STYLE.bun, HAIR_STYLE.ponytail, HAIR_STYLE.curly],
    male: [HAIR_STYLE.short, HAIR_STYLE.curly, HAIR_STYLE.bald, HAIR_STYLE.short]
  },
  hairColors: ["#1c1410", "#2b1a12", "#6b4226", "#8a4b2a", "#d4a35c", "#7a7a7a"],
  tops: [
    "#ca8a04",
    "#0ea5e9",
    "#f97316",
    "#14b8a6",
    "#78716c",
    "#a3e635",
    "#6366f1",
    "#ec4899",
    "#0369a1",
    "#be123c",
    "#4d7c0f",
    "#f59e0b"
  ],
  bottoms: ["#1e293b", "#27272a", "#334155", "#1e3a8a", "#44403c"],
  glasses: [false, false, true],
  beard: [false, true]
} as const;
