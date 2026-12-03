import { DEFAULT_OFFICE_URL } from "../../settings/const";
import { officeUrlSchema } from "../../settings/schema/office-url.schema";
import type { SavedSettings } from "../../settings/types/saved-settings";
import type { Prompter } from "../types/prompter";
import { askValid } from "../utils/ask-valid";

export const askOfficeUrl = (prompter: Prompter, saved: SavedSettings) => {
  prompter.say("\nWhere the office runs: it serves the page there, and GitHub sends people back there.");
  return askValid(prompter, "Office address", saved.officeUrl ?? DEFAULT_OFFICE_URL, officeUrlSchema);
};
