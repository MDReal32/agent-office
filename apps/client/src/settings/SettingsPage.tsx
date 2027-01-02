import type { OfficeSessionKeeper } from "../session/session-keeper";
import { BackIcon } from "./BackIcon";
import { LimitSettings } from "./LimitSettings";

interface SettingsPageProps {
  keeper: OfficeSessionKeeper;
  onLeave: () => void;
}

export const SettingsPage = ({ keeper, onLeave }: SettingsPageProps) => (
  <main className="min-h-0 flex-1 overflow-y-auto bg-neutral-950">
    <div className="mx-auto flex max-w-4xl flex-col gap-8 px-4 py-6 sm:px-6 sm:py-10">
      <header className="flex items-center gap-2">
        <button
          type="button"
          onClick={onLeave}
          aria-label="Back to the office"
          title="Back to the office"
          className="-ml-2 flex size-10 shrink-0 items-center justify-center rounded-xl text-neutral-300 transition-colors hover:bg-white/10 hover:text-neutral-100"
        >
          <BackIcon />
        </button>
        <h1 className="font-semibold text-2xl text-neutral-100">Settings</h1>
      </header>
      <LimitSettings keeper={keeper} />
    </div>
  </main>
);
