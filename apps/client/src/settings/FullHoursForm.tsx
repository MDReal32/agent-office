import type { FullHours, FullHoursChoice } from "@agent-office/api";
import { useId, useState } from "react";

import { FIELD_CLASS, LABEL_CLASS, PRIMARY_BUTTON_CLASS } from "../panels/form/const";
import { useFormSubmit } from "../panels/form/use-form-submit";
import { useUnsavedWarning } from "../panels/form/use-unsaved-warning";
import { describeFullHours } from "./describe-full-hours";

interface FullHoursFormProps {
  hours: FullHours;
  mayChoose: boolean;
  onChoose: (choice: FullHoursChoice) => Promise<void>;
}

/**
 * Switches the hours of full use on and off at once, and saves other times for them.
 */
export const FullHoursForm = ({ hours, mayChoose, onChoose }: FullHoursFormProps) => {
  const [from, setFrom] = useState(hours.from);
  const [to, setTo] = useState(hours.to);
  const title = useId();
  const times = useFormSubmit(() => onChoose({ enabled: hours.enabled, from, to }));
  const toggle = useFormSubmit(() => onChoose({ enabled: !hours.enabled, from, to }));
  const saving = times.saving || toggle.saving;
  const error = times.error ?? toggle.error;
  const changed = from !== hours.from || to !== hours.to;
  useUnsavedWarning(changed);

  return (
    <form
      onSubmit={times.submit}
      onReset={toggle.submit}
      className="flex flex-col gap-3 border-white/10 border-t pt-4"
      aria-labelledby={title}
    >
      <div className="flex items-center justify-between gap-3">
        <h4 id={title} className="font-medium text-neutral-100 text-sm">
          Full limit hours
        </h4>
        {mayChoose && (
          <button
            type="reset"
            role="switch"
            aria-checked={hours.enabled}
            aria-labelledby={title}
            disabled={saving}
            className={`relative h-7 w-12 shrink-0 rounded-full transition-colors ${hours.enabled ? "bg-sky-500" : "bg-neutral-700"}`}
          >
            <span
              className={`absolute top-1 left-1 size-5 rounded-full bg-white transition-transform ${hours.enabled ? "translate-x-5" : ""}`}
            />
          </button>
        )}
      </div>
      <p className="text-neutral-400 text-sm">{describeFullHours(hours)}</p>
      {mayChoose && (
        <div className="grid grid-cols-2 gap-3">
          <label className={LABEL_CLASS}>
            From
            <input
              type="time"
              required
              value={from}
              onChange={event => setFrom(event.target.value)}
              className={`${FIELD_CLASS} py-2`}
            />
          </label>
          <label className={LABEL_CLASS}>
            To
            <input
              type="time"
              required
              value={to}
              onChange={event => setTo(event.target.value)}
              className={`${FIELD_CLASS} py-2`}
            />
          </label>
        </div>
      )}
      {error && <p className="wrap-anywhere text-red-400 text-xs">{error}</p>}
      {mayChoose && changed && (
        <button type="submit" disabled={saving} className={`${PRIMARY_BUTTON_CLASS} self-end py-2`}>
          {saving ? "Saving…" : "Save times"}
        </button>
      )}
    </form>
  );
};
