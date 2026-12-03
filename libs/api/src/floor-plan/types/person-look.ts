import type { HairStyle } from "./hair-style";

/**
 * How a person's figure is drawn, fixed in their agent file so they look the same on every visit.
 * Colours are `#rrggbb` hex strings.
 */
export interface PersonLook {
  skin: string;
  hair: HairStyle;
  hairColor: string;
  top: string;
  bottom: string;
  glasses: boolean;
  beard: boolean;
}
