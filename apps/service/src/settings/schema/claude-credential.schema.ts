import { z } from "zod";

import { CLAUDE_CREDENTIAL } from "../const";

export const claudeCredentialSchema = z.enum([CLAUDE_CREDENTIAL.login, CLAUDE_CREDENTIAL.token]);
