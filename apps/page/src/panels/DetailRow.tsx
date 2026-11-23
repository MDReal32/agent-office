import type { ReactNode } from "react";

interface DetailRowProps {
  label: string;
  children: ReactNode;
}

export const DetailRow = ({ label, children }: DetailRowProps) => (
  <div className="flex flex-col gap-0.5">
    <dt className="text-xs text-slate-400 uppercase">{label}</dt>
    <dd className="max-h-40 overflow-y-auto whitespace-pre-wrap text-sm">{children}</dd>
  </div>
);
