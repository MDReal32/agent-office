interface SessionNoteProps {
  assistant: string;
  coordinator: string;
  onLeave: () => void;
}

/**
 * Stands where the field is while a Claude Code session outside the office is read, which the office
 * can't write to, so that nothing meant for the assistant reaches the coordinator.
 */
export const SessionNote = ({ assistant, coordinator, onLeave }: SessionNoteProps) => (
  <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 px-4 py-3 text-sm text-neutral-400">
    <p>{assistant} works in Claude Code. Write to them there.</p>
    <button type="button" onClick={onLeave} className="cursor-pointer text-sky-300 hover:text-sky-200">
      Write to {coordinator}
    </button>
  </div>
);
