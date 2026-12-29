import type { OfficeSessionKeeper } from "../session/session-keeper";
import { LimitSettings } from "./LimitSettings";

interface SettingsPageProps {
  keeper: OfficeSessionKeeper;
  onLeave: () => void;
}

export const SettingsPage = ({ keeper, onLeave }: SettingsPageProps) => (
  <main className="min-h-0 flex-1 overflow-y-auto bg-neutral-950">
    <div className="mx-auto flex max-w-4xl flex-col gap-8 px-4 py-6 sm:px-6 sm:py-10">
      <header className="flex items-center justify-between gap-4">
        <h1 className="font-semibold text-2xl text-neutral-100">Settings</h1>
        <button
          type="button"
          onClick={onLeave}
          className="rounded-lg px-3 py-2 text-neutral-300 text-sm hover:bg-white/10 hover:text-neutral-100"
        >
          Back to the office
        </button>
      </header>
      <LimitSettings keeper={keeper} />
    </div>
  </main>
);
