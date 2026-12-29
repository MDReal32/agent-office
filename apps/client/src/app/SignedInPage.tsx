import { unsavedForms } from "../panels/form/unsaved-forms";
import type { OfficeSessionKeeper } from "../session/session-keeper";
import { SettingsPage } from "../settings/SettingsPage";
import { OFFICE_PATH, SETTINGS_PATH } from "./const";
import { OfficePage } from "./OfficePage";
import { usePagePath } from "./use-page-path";

interface SignedInPageProps {
  keeper: OfficeSessionKeeper;
}

export const SignedInPage = ({ keeper }: SignedInPageProps) => {
  const { path, open } = usePagePath();

  const leaveFor = (next: string) => {
    if (unsavedForms.size === 0 || window.confirm("Leave this page? What you typed and didn't save will be lost.")) {
      open(next);
    }
  };

  if (path === SETTINGS_PATH) {
    return <SettingsPage keeper={keeper} onLeave={() => leaveFor(OFFICE_PATH)} />;
  }

  return <OfficePage keeper={keeper} onOpenSettings={() => leaveFor(SETTINGS_PATH)} />;
};
