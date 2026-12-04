import { describe, expect, it } from "vitest";

import { buildWriterInstructions } from "./build-writer-instructions";

describe("buildWriterInstructions", () => {
  it("names the writer's paths, programs and commands, and the wait for a clean checkout", () => {
    const instructions = buildWriterInstructions({
      paths: ["docs/departments", ".claude/agents"],
      programs: ["git", "gh"],
      commands: ["yarn nx run docs:check"],
      cleanCheckout: true
    });

    expect(instructions).toContain("only files inside `docs/departments`, `.claude/agents`");
    expect(instructions).toContain("calls to `git`, `gh`, and exactly `yarn nx run docs:check`");
    expect(instructions).toContain("the checkout is clean and pushed");
  });

  it("says no command runs and nothing waits when the writer names neither", () => {
    const instructions = buildWriterInstructions({ paths: ["docs"], programs: [], commands: [], cleanCheckout: false });

    expect(instructions).toContain("runs no Bash commands for you");
    expect(instructions).not.toContain("clean and pushed");
  });
});
