import type { OfficeState } from "../office-state/types/office-state";
import { WorkingNote } from "./WorkingNote";

interface ChatStatusProps {
  office: OfficeState;
  conversationId: string | null;
}

/**
 * What the conversation's other side is doing now: PM working or its session ended, or a Claude Code
 * session at work.
 */
export const ChatStatus = ({ office, conversationId }: ChatStatusProps) => {
  if (conversationId !== null) {
    return office.desks[conversationId]?.status === "working" ? <WorkingNote>Claude is working…</WorkingNote> : null;
  }

  if (office.sessionEnded !== null) {
    return (
      <p className="text-xs text-red-400">
        PM's session has {office.sessionEnded === "failed" ? "failed" : "closed"}. Restart the office service to talk to
        PM again.
      </p>
    );
  }

  return office.turnInProgress ? <WorkingNote>PM is working…</WorkingNote> : null;
};
