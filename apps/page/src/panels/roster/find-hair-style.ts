import { HAIR_STYLE } from "@agent-office/api";

export const findHairStyle = (value: string) => Object.values(HAIR_STYLE).find(hair => hair === value);
