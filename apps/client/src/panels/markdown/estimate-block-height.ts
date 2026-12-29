import type { ExtraProps } from "react-markdown";

const CHARACTERS_PER_LINE = 48;
const LINE_HEIGHT_PX = 20;

/** About how high a block stands on a phone, in pixels, for as long as it hasn't been measured. */
export const estimateBlockHeight = (node: ExtraProps["node"]) => {
  const length = (node?.position?.end.offset ?? 0) - (node?.position?.start.offset ?? 0);
  return Math.max(1, Math.ceil(length / CHARACTERS_PER_LINE)) * LINE_HEIGHT_PX;
};
