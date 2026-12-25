import { useRef } from "react";

import { useFocusWhenLost } from "./use-focus-when-lost";

export const RosterHeader = () => {
  const heading = useRef<HTMLHeadingElement>(null);
  useFocusWhenLost(heading);

  return (
    <div className="pr-8">
      <h2 ref={heading} tabIndex={-1} className="font-semibold text-neutral-100">
        Rooms and agents
      </h2>
      <p className="text-xs text-neutral-400">Saved to the workspace, shown on the floor plan at once.</p>
    </div>
  );
};
