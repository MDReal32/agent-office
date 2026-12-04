import { githubOrgSchema } from "../schema/github-org.schema";
import type { Prompter } from "../types/prompter";
import { askValid } from "../utils/ask-valid";

/**
 * Asks which GitHub organization's members may enter. It is kept in the workspace's `office.yml`,
 * since the workspace decides who may enter.
 */
export const askGithubOrg = (prompter: Prompter, savedGithubOrg: string | null) => {
  prompter.say("\nWho may enter: the members of one GitHub organization.");
  return askValid(prompter, "GitHub organization", savedGithubOrg ?? "", githubOrgSchema);
};
