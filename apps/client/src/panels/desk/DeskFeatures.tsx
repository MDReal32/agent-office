import type { FeatureOverview } from "@agent-office/api";

import { FEATURE_STATE_LABEL, OPEN_FEATURE_STATES } from "../work/const";
import { DESK_FEATURES_SHOWN } from "./const";

interface DeskFeaturesProps {
  features: FeatureOverview[];
}

export const DeskFeatures = ({ features }: DeskFeaturesProps) => {
  const sorted = [...features].sort(
    (one, other) => OPEN_FEATURE_STATES.indexOf(one.state) - OPEN_FEATURE_STATES.indexOf(other.state)
  );
  const hidden = sorted.length - DESK_FEATURES_SHOWN;

  if (sorted.length === 0) {
    return "Nothing open right now";
  }

  return (
    <ul className="flex flex-col gap-1.5">
      {sorted.slice(0, DESK_FEATURES_SHOWN).map(({ id, title, state }) => (
        <li key={id} className="flex items-baseline justify-between gap-3">
          <span className="line-clamp-2">{title}</span>
          <span className={`shrink-0 text-xs ${state === "parked" ? "text-red-300" : "text-neutral-400"}`}>
            {FEATURE_STATE_LABEL[state]}
          </span>
        </li>
      ))}
      {hidden > 0 && <li className="text-neutral-400 text-xs">and {hidden} more in the work panel</li>}
    </ul>
  );
};
