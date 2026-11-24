import type { OfficeState } from "../office-state/types/office-state";

interface ChatStatusProps {
  office: OfficeState;
}

export const ChatStatus = ({ office }: ChatStatusProps) => {
  if (office.sessionEnded !== null) {
    return (
      <p className="text-red-400">
        PM's session has {office.sessionEnded === "failed" ? "failed" : "closed"}. Restart the office service to talk to
        PM again.
      </p>
    );
  }

  if (office.turnInProgress) {
    return (
      <p className="flex items-center gap-2 text-neutral-300">
        <span className="size-1.5 animate-pulse rounded-full bg-(--accent)" />
        PM is working…
      </p>
    );
  }

  return <p className="text-neutral-500">Enter sends, Shift+Enter adds a line.</p>;
};
