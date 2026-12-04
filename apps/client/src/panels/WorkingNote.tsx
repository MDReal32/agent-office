import type { ReactNode } from "react";

interface WorkingNoteProps {
  children: ReactNode;
}

export const WorkingNote = ({ children }: WorkingNoteProps) => (
  <p className="flex items-center gap-2 text-xs text-neutral-300">
    <span className="size-1.5 animate-pulse rounded-full bg-(--accent)" />
    {children}
  </p>
);
