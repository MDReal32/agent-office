import type { ReactNode } from "react";

interface WorkingNoteProps {
  children: ReactNode;
}

export const WorkingNote = ({ children }: WorkingNoteProps) => (
  <p className="wrap-anywhere flex items-center gap-2 text-neutral-300 text-xs">
    <span className="size-1.5 shrink-0 animate-pulse rounded-full bg-(--accent)" />
    {children}
  </p>
);
