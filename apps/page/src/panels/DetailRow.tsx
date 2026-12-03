import type { ReactNode } from "react";

interface DetailRowProps {
  label: string;
  children: ReactNode;
}

export const DetailRow = ({ label, children }: DetailRowProps) => (
  <div className="flex flex-col gap-0.5">
    <dt className="text-xs text-neutral-500 uppercase">{label}</dt>
    <dd className="max-h-40 overflow-y-auto whitespace-pre-wrap text-sm text-neutral-200">{children}</dd>
  </div>
);
