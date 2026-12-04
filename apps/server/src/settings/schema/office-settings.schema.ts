import { z } from "zod";

import { CLAUDE_CREDENTIAL, DEFAULT_GITHUB_HOST, DEFAULT_OFFICE_URL } from "../const";
import { claudeCredentialSchema } from "./claude-credential.schema";
import { githubHostSchema } from "./github-host.schema";
import { officeUrlSchema } from "./office-url.schema";

export const officeSettingsSchema = z
  .object({
    officeUrl: officeUrlSchema.default(DEFAULT_OFFICE_URL),
    githubHost: githubHostSchema.default(DEFAULT_GITHUB_HOST),
    githubClientId: z.string().min(1).optional(),
    githubClientSecret: z.string().min(1).optional(),
    claudeCredential: claudeCredentialSchema.default(CLAUDE_CREDENTIAL.login),
    claudeToken: z.string().min(1).optional()
  })
  .refine(settings => settings.claudeCredential !== CLAUDE_CREDENTIAL.token || settings.claudeToken, {
    message: "the agents sign in to Claude with a token, but no token is saved",
    path: ["claudeToken"]
  });
