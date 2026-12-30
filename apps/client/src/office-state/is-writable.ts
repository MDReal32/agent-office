import { type Occupant, SESSION_DESK_PREFIX } from "@agent-office/api";

/** Whether the chat can be opened with somebody: any agent but the Claude Code sessions outside the office. */
export const isWritable = ({ id, kind }: Pick<Occupant, "id" | "kind">) =>
  kind === "agent" && !id.startsWith(SESSION_DESK_PREFIX);
