import type { OfficeState } from "../office-state/types/office-state";
import { formatPersonName } from "../scene/format-person-name";
import { findCoordinatorName } from "./find-coordinator-name";
import { WorkingNote } from "./WorkingNote";

interface ChatStatusProps {
  office: OfficeState;
  conversationId: string | null;
}

/**
 * What the conversation's other side is doing now: the coordinator working or its session stopped, or another
 * agent at work.
 */
export const ChatStatus = ({ office, conversationId }: ChatStatusProps) => {
  const desk = office.desks.get(conversationId ?? office.coordinator);
  const isWorking = desk?.status === "working";
  if (conversationId !== null) {
    return desk && isWorking ? <WorkingNote>{formatPersonName(desk.occupant)} is working…</WorkingNote> : null;
  }

  const coordinator = findCoordinatorName(office);
  if (office.pmStopped) {
    return <p className="text-xs text-red-400">{coordinator}'s session stopped. Your next message starts it again.</p>;
  }

  return office.turnInProgress || isWorking ? <WorkingNote>{coordinator} is working…</WorkingNote> : null;
};
