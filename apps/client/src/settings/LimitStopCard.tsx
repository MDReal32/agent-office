import type { LimitStop, LimitWindow, PlanLimitWindow, StopChoice } from "@agent-office/api";
import type { ReactNode } from "react";

import { LIMIT_ROWS_CLASS } from "../panels/limits/const";
import { LimitRow } from "../panels/limits/LimitRow";
import { SETTINGS_CARD_CLASS, WINDOW_TITLE } from "./const";
import { describeStop } from "./describe-stop";
import { LimitStopForm } from "./LimitStopForm";

interface LimitStopCardProps {
  window: LimitWindow;
  stop: LimitStop;
  usage: PlanLimitWindow | null;
  mayChoose: boolean;
  children?: ReactNode;
  onChoose: (window: LimitWindow, choice: StopChoice | null) => Promise<void>;
}

export const LimitStopCard = ({ window, stop, usage, mayChoose, children, onChoose }: LimitStopCardProps) => {
  const title = WINDOW_TITLE[window];

  return (
    <section aria-label={title} className={SETTINGS_CARD_CLASS}>
      <div className="flex flex-col gap-2">
        <h3 className="font-semibold text-neutral-100">{title}</h3>
        <div className={LIMIT_ROWS_CLASS}>
          <LimitRow label="Used" name={title} window={usage} />
        </div>
        <p className="text-neutral-400 text-sm">{describeStop(stop)}</p>
      </div>
      {mayChoose && <LimitStopForm stop={stop} onChoose={choice => onChoose(window, choice)} />}
      {children}
    </section>
  );
};
