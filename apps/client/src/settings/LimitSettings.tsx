import { usePlanLimits } from "../panels/limits/use-plan-limits";
import type { OfficeSessionKeeper } from "../session/session-keeper";
import { FullHoursForm } from "./FullHoursForm";
import { LimitStopCard } from "./LimitStopCard";
import { useLimitStops } from "./use-limit-stops";

interface LimitSettingsProps {
  keeper: OfficeSessionKeeper;
}

export const LimitSettings = ({ keeper }: LimitSettingsProps) => {
  const { stops, error, choose, chooseFullHours } = useLimitStops(keeper);
  const { limits } = usePlanLimits(keeper);
  const shared = { mayChoose: keeper.superadmin, onChoose: choose };

  return (
    <section className="flex flex-col gap-4">
      <div>
        <h2 className="font-semibold text-lg text-neutral-100">Claude limits</h2>
        <p className="text-neutral-400 text-sm">
          The office shares your Claude plan with you. Here you say how much of each limit it may use before it stops by
          itself.
        </p>
        {!keeper.superadmin && (
          <p className="mt-1 text-neutral-400 text-sm">Only the office's superadmin can change this.</p>
        )}
      </div>
      {error && <p className="wrap-anywhere text-red-400 text-sm">{error}</p>}
      {!stops && !error && <p className="text-neutral-500 text-sm">Reading the settings…</p>}
      {stops && (
        <div className="grid items-start gap-4 md:grid-cols-2">
          <LimitStopCard window="five-hour" stop={stops.fiveHour} usage={limits?.fiveHour ?? null} {...shared}>
            <FullHoursForm hours={stops.fullHours} mayChoose={keeper.superadmin} onChoose={chooseFullHours} />
          </LimitStopCard>
          <LimitStopCard window="weekly" stop={stops.weekly} usage={limits?.weekly ?? null} {...shared} />
        </div>
      )}
    </section>
  );
};
