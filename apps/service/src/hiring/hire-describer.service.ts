import { HR_AGENT_ID } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";

import { AgentFilesService } from "../roster/agent-files.service";
import { RUN_DRAFT_QUERY } from "../roster/const";
import { AgentNotFoundException } from "../roster/exceptions/agent-not-found.exception";
import type { RunDraftQuery } from "../roster/types/run-draft-query";
import { readStructuredResult } from "../roster/utils/read-structured-result";
import { AGENT_ENVIRONMENT } from "../session/const";
import { WORKSPACE_ROOT } from "../workspace/const";
import { HIRE_DESCRIPTION_TASK, HIRE_DESCRIPTION_TIMEOUT_MS } from "./const";
import { HireFailedException } from "./exceptions/hire-failed.exception";
import { hireDescriptionSchema } from "./schema/hire-description.schema";
import type { HirePromptContext } from "./types/hire-prompt-context";
import { buildHireDescriptionOptions } from "./utils/build-hire-description-options";
import { buildHirePrompt } from "./utils/build-hire-prompt";

/**
 * Asks HR for a hire's branch name, commit message, pull request and announcement, written to the
 * workspace's own rules. A workspace without HR, or a branch named like the base one, is refused.
 */
@Injectable()
export class HireDescriberService {
  constructor(
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    @Inject(AGENT_ENVIRONMENT) private readonly environment: Record<string, string | undefined>,
    @Inject(RUN_DRAFT_QUERY) private readonly runQuery: RunDraftQuery,
    private readonly agents: AgentFilesService
  ) {}

  async describe(context: HirePromptContext) {
    const hr = this.agents.list().find(({ id }) => id === HR_AGENT_ID);
    if (!hr) {
      throw new AgentNotFoundException(HR_AGENT_ID);
    }

    const abortController = new AbortController();
    const timeout = setTimeout(() => abortController.abort(), HIRE_DESCRIPTION_TIMEOUT_MS);
    try {
      const options = buildHireDescriptionOptions(
        this.workspaceRoot,
        this.environment,
        hr.instructions,
        abortController
      );
      const prompt = `${HIRE_DESCRIPTION_TASK}\n\n${buildHirePrompt(context)}`;
      const description = await readStructuredResult(
        this.runQuery({ prompt, options }),
        hireDescriptionSchema,
        reason => new HireFailedException(reason)
      );
      if (description.branch === context.baseBranch) {
        throw new HireFailedException(`HR named the base branch, ${context.baseBranch}, as the new one`);
      }

      return description;
    } finally {
      clearTimeout(timeout);
    }
  }
}
