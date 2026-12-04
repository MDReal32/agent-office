import { DEFAULT_GITHUB_HOST } from "../../settings/const";
import { githubHostSchema } from "../../settings/schema/github-host.schema";
import type { SavedSettings } from "../../settings/types/saved-settings";
import type { Prompter } from "../types/prompter";
import { askValid } from "../utils/ask-valid";

export const askGithubHost = (prompter: Prompter, saved: SavedSettings) => {
  prompter.say("\nPeople sign in with GitHub: github.com, or the host of a GitHub Enterprise Server.");
  return askValid(prompter, "GitHub host", saved.githubHost ?? DEFAULT_GITHUB_HOST, githubHostSchema);
};
