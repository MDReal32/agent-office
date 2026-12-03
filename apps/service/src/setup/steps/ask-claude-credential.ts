import { CLAUDE_CREDENTIAL } from "../../settings/const";
import type { SavedSettings } from "../../settings/types/saved-settings";
import type { Prompter } from "../types/prompter";
import { askRequiredSecret } from "../utils/ask-required-secret";

const CLAUDE_CREDENTIAL_CHOICES = [
  { value: CLAUDE_CREDENTIAL.login, label: "This machine's Claude Code login" },
  { value: CLAUDE_CREDENTIAL.token, label: "A token from `claude setup-token`" }
];

/**
 * Asks how the owner's agents sign in to Claude. It pays for the owner's own work only.
 */
export const askClaudeCredential = async (prompter: Prompter, saved: SavedSettings) => {
  prompter.say("\nHow your agents sign in to Claude. It pays for your own work only.");
  const savedCredential =
    saved.claudeCredential === CLAUDE_CREDENTIAL.token ? CLAUDE_CREDENTIAL.token : CLAUDE_CREDENTIAL.login;
  const claudeCredential = await prompter.choose("Claude sign-in", CLAUDE_CREDENTIAL_CHOICES, savedCredential);
  if (claudeCredential === CLAUDE_CREDENTIAL.login) {
    return { claudeCredential };
  }

  return {
    claudeCredential,
    claudeToken: await askRequiredSecret(
      prompter,
      "Claude token",
      saved.claudeToken,
      "The token is needed, or choose this machine's login."
    )
  };
};
