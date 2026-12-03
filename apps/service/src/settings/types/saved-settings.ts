import type { SettingKey } from "./setting-key";

export type SavedSettings = Partial<Record<SettingKey, string>>;
