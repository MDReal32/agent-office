import { useRef } from "react";

import { useFocusWhenLost } from "./use-focus-when-lost";

interface PanelHeaderProps {
  title: string;
  note: string;
}

export const PanelHeader = ({ title, note }: PanelHeaderProps) => {
  const heading = useRef<HTMLHeadingElement>(null);
  useFocusWhenLost(heading);

  return (
    <div className="beside:pr-8">
      <h2 ref={heading} tabIndex={-1} className="font-semibold text-neutral-100">
        {title}
      </h2>
      <p className="text-xs text-neutral-400">{note}</p>
    </div>
  );
};
