import { z } from "zod";

import { SettingsInvalidError } from "../errors/settings-invalid.error";
import { officeSettingsSchema } from "../schema/office-settings.schema";
import type { SavedSettings } from "../types/saved-settings";
import { applySettingOverrides } from "./apply-setting-overrides";

export const resolveOfficeSettings = (saved: SavedSettings, environment: NodeJS.ProcessEnv) => {
  const parsed = officeSettingsSchema.safeParse(applySettingOverrides(saved, environment));
  if (!parsed.success) {
    throw new SettingsInvalidError(z.prettifyError(parsed.error));
  }

  return parsed.data;
};
