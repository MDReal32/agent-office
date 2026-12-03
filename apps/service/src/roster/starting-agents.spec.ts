import { readdirSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { AGENT_FILE_EXTENSION } from "../floor-plan/const";
import { STARTING_AGENTS_DIRECTORY } from "../testing/const";
import { rosterAgentSchema } from "./schema/roster-agent.schema";
import { readAgentFile } from "./utils/read-agent-file";

const startingAgentFiles = readdirSync(STARTING_AGENTS_DIRECTORY).filter(name => name.endsWith(AGENT_FILE_EXTENSION));

describe("the office's starting agents", () => {
  it("ships HR", () => {
    expect(startingAgentFiles).toContain("hr.md");
  });

  it.each(startingAgentFiles)("reads %s as an agent the page could save, named after its file", fileName => {
    const { agent } = readAgentFile(join(STARTING_AGENTS_DIRECTORY, fileName));

    expect(rosterAgentSchema.safeParse(agent).error).toBeUndefined();
    expect(`${agent.id}${AGENT_FILE_EXTENSION}`).toBe(fileName);
    expect(agent.instructions).not.toBe("");
  });
});
