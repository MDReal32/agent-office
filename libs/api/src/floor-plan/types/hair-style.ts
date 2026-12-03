import type { HAIR_STYLE } from "../const";

export type HairStyle = (typeof HAIR_STYLE)[keyof typeof HAIR_STYLE];
