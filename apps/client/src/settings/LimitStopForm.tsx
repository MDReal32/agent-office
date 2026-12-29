import { HIGHEST_STOP, type LimitStop, LOWEST_STOP, STOP_HOLDS, type StopChoice } from "@agent-office/api";
import { useId, useState } from "react";

import { formatPercent } from "../locale/format-percent";
import { BUTTON_CLASS, FIELD_CLASS, LABEL_CLASS, PRIMARY_BUTTON_CLASS } from "../panels/form/const";
import { useFormSubmit } from "../panels/form/use-form-submit";
import { useUnsavedWarning } from "../panels/form/use-unsaved-warning";
import { HOLD_LABEL, STOP_STEP } from "./const";
import { toAllowedStop } from "./to-allowed-stop";

interface LimitStopFormProps {
  stop: LimitStop;
  onChoose: (choice: StopChoice | null) => Promise<void>;
}

export const LimitStopForm = ({ stop, onChoose }: LimitStopFormProps) => {
  const [stopAt, setStopAt] = useState(toAllowedStop(stop.stopAt));
  const [hold, setHold] = useState<StopChoice["hold"]>(stop.isChosen && !stop.until ? "always" : "week");
  const slider = useId();
  const chosen = useFormSubmit(() => onChoose({ stopAt, hold }));
  const usual = useFormSubmit(async () => {
    await onChoose(null);
    setStopAt(toAllowedStop(stop.usualStopAt));
  });
  const saving = chosen.saving || usual.saving;
  const error = chosen.error ?? usual.error;
  useUnsavedWarning(stopAt !== toAllowedStop(stop.stopAt));

  return (
    <form onSubmit={chosen.submit} onReset={usual.submit} className="flex flex-col gap-4">
      <div className="flex flex-col gap-2">
        <div className="flex items-baseline justify-between gap-3">
          <label htmlFor={slider} className="text-sm text-neutral-300">
            Start nothing new from
          </label>
          <output htmlFor={slider} className="font-semibold text-2xl text-neutral-100 tabular-nums">
            {formatPercent(stopAt)}
          </output>
        </div>
        <input
          id={slider}
          type="range"
          min={0}
          max={HIGHEST_STOP}
          step={STOP_STEP}
          value={stopAt}
          onChange={event => setStopAt(toAllowedStop(event.target.valueAsNumber))}
          className="h-6 w-full accent-sky-500"
        />
        <div aria-hidden="true" className="relative flex justify-between text-neutral-500 text-xs tabular-nums">
          <span>{formatPercent(0)}</span>
          <span className="absolute -translate-x-1/2" style={{ left: `${LOWEST_STOP}%` }}>
            {formatPercent(LOWEST_STOP)}
          </span>
          <span>{formatPercent(HIGHEST_STOP)}</span>
        </div>
      </div>
      <label className={LABEL_CLASS}>
        How long
        <select
          value={hold}
          onChange={event => setHold(STOP_HOLDS.find(name => name === event.target.value) ?? hold)}
          className={`${FIELD_CLASS} py-2`}
        >
          {STOP_HOLDS.map(name => (
            <option key={name} value={name}>
              {HOLD_LABEL[name]}
            </option>
          ))}
        </select>
      </label>
      {error && <p className="wrap-anywhere text-red-400 text-xs">{error}</p>}
      <div className="flex flex-wrap justify-end gap-2">
        {stop.isChosen && (
          <button type="reset" disabled={saving} className={`${BUTTON_CLASS} py-2`}>
            Back to the usual {formatPercent(stop.usualStopAt)}
          </button>
        )}
        <button type="submit" disabled={saving} className={`${PRIMARY_BUTTON_CLASS} py-2`}>
          {saving ? "Saving…" : "Save"}
        </button>
      </div>
    </form>
  );
};
