import { existsSync, readFileSync } from "node:fs";

import { claudeSettingsSchema } from "../schema/claude-settings.schema";

export const readClaudeSettings = (settingsFile: string) =>
  claudeSettingsSchema.parse(existsSync(settingsFile) ? JSON.parse(readFileSync(settingsFile, "utf8")) : {});
