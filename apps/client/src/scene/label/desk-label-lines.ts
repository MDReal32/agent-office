import type { DeskState } from "../../office-state/types/desk-state";
import { formatDeskCaption } from "../format-desk-caption";
import { formatDeskTitle } from "../format-desk-title";
import { formatHiringCaption } from "../format-hiring-caption";
import { LABEL_COLOR } from "./const";
import type { LabelLine } from "./types/label-line";

/**
 * A desk label's lines, top to bottom: the small caption, or the pull request an agent is hired in, the name, what the agent is doing while it
 * works, and the last tool it was refused.
 */
export const deskLabelLines = (desk: DeskState) => {
  const lines: LabelLine[] = [];
  const caption = formatHiringCaption(desk.occupant) ?? formatDeskCaption(desk.occupant);
  if (caption) {
    lines.push({ text: caption, fontSize: 10, fontWeight: 600, color: LABEL_COLOR.caption, letterSpacing: 0.4 });
  }

  lines.push({ text: formatDeskTitle(desk.occupant), fontSize: 14, fontWeight: 500, color: LABEL_COLOR.title });

  if (desk.status === "working") {
    lines.push({ text: desk.tool ?? "thinking", fontSize: 12, fontWeight: 400, color: LABEL_COLOR.activity });
  }
  if (desk.refusedTool) {
    lines.push({ text: `refused ${desk.refusedTool}`, fontSize: 12, fontWeight: 400, color: LABEL_COLOR.refused });
  }

  return lines;
};
