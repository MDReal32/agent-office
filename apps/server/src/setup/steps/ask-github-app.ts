import { GITHUB_CALLBACK_PATH } from "@agent-office/api";

import type { SavedSettings } from "../../settings/types/saved-settings";
import { GITHUB_CHECK_RESULT } from "../const";
import type { GithubAppAnswers } from "../types/github-app-answers";
import type { GithubAppPlace } from "../types/github-app-place";
import type { Prompter } from "../types/prompter";
import { askRequiredSecret } from "../utils/ask-required-secret";
import { checkGithubApp } from "../utils/check-github-app";

/**
 * Asks for the GitHub App's client ID and secret until GitHub accepts them.
 */
export const askGithubApp = async (
  prompter: Prompter,
  place: GithubAppPlace,
  saved: SavedSettings
): Promise<GithubAppAnswers> => {
  prompter.say(`\nThe office signs people in with a GitHub App on ${place.host}. In the App's settings:`);
  prompter.say(`  - Callback URL: ${new URL(GITHUB_CALLBACK_PATH, place.officeUrl).href}`);
  prompter.say('  - Permission: Organization, "Members", read-only');
  prompter.say(`  - Installed on: ${place.githubOrg ?? "the organization office.yml names under sign-in, github-org"}`);

  while (true) {
    const githubClientId = await prompter.ask("Client ID", saved.githubClientId);
    if (!githubClientId) {
      prompter.say("  The client ID is needed.");
      continue;
    }

    const app = {
      githubClientId,
      githubClientSecret: await askRequiredSecret(
        prompter,
        "Client secret",
        saved.githubClientSecret,
        "The client secret is needed."
      )
    };
    prompter.say(`  Checking them with ${place.host}…`);
    if ((await checkGithubApp(place.host, app)) === GITHUB_CHECK_RESULT.accepted) {
      prompter.say("  GitHub accepts them.");
      return app;
    }

    prompter.say("  GitHub refused this client ID and secret. Check them and try again.");
  }
};
