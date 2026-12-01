import type { CanUseTool } from "@anthropic-ai/claude-agent-sdk";
import type { OfficeEvent } from "@example-org/office-api";
import { describe, expect, it } from "vitest";

import { OfficeEventBus } from "../../events/office-event-bus.service";
import { TaskRegistry } from "../../events/task-registry";
import { READ_ONLY_DENIAL } from "../const";
import { createHrToolApproval } from "./create-hr-tool-approval";

const setUp = () => {
  const events = new OfficeEventBus();
  const published: OfficeEvent[] = [];
  events.stream().subscribe(event => published.push(event));
  const approve = createHrToolApproval(events, new TaskRegistry(), "hr-policy", "/workspace");
  const options = {
    signal: new AbortController().signal,
    toolUseID: "tool-1",
    requestId: "request-1"
  } satisfies Parameters<CanUseTool>[2];

  return { approve, published, options };
};

describe("createHrToolApproval", () => {
  it.each(["Edit", "Write", "MultiEdit", "NotebookEdit"])("lets HR %s a file it owns", async tool => {
    const { approve, published, options } = setUp();
    const input = { file_path: "/workspace/docs/departments/hr/RULES.md" };

    await expect(approve(tool, input, options)).resolves.toEqual({ behavior: "allow", updatedInput: input });
    expect(published).toEqual([]);
  });

  it("denies a write outside the files HR owns, and says who asked", async () => {
    const { approve, published, options } = setUp();

    await expect(
      approve("Write", { file_path: "/workspace/apps/server/office/src/main.ts" }, options)
    ).resolves.toEqual({
      behavior: "deny",
      message: READ_ONLY_DENIAL
    });
    expect(published).toEqual([{ type: "permission.denied", actorId: "hr-policy", tool: "Write" }]);
  });

  it("denies a path that leaves the workspace and a call without a path", async () => {
    const { approve, options } = setUp();

    await expect(
      approve("Edit", { file_path: "docs/departments/../../../etc/passwd" }, options)
    ).resolves.toMatchObject({
      behavior: "deny"
    });
    await expect(approve("Edit", {}, options)).resolves.toMatchObject({ behavior: "deny" });
    await expect(approve("Edit", { file_path: 7 }, options)).resolves.toMatchObject({ behavior: "deny" });
  });

  it("lets HR run git, gh and the docs check", async () => {
    const { approve, options } = setUp();
    const input = { command: "git add -A && git commit -m 'docs: x'" };

    await expect(approve("Bash", input, options)).resolves.toEqual({ behavior: "allow", updatedInput: input });
  });

  it("denies a command that runs anything else, substitutes or redirects", async () => {
    const { approve, published, options } = setUp();

    for (const command of ["rm -rf docs", "git status && rm file", "echo $(git status)", "git status > out"]) {
      await expect(approve("Bash", { command }, options)).resolves.toEqual({
        behavior: "deny",
        message: READ_ONLY_DENIAL
      });
    }
    expect(published).toHaveLength(4);
  });

  it("denies a Bash call without a command", async () => {
    const { approve, options } = setUp();

    await expect(approve("Bash", {}, options)).resolves.toMatchObject({ behavior: "deny" });
  });

  it("denies every other tool, as the read-only denial does", async () => {
    const { approve, published, options } = setUp();

    await expect(approve("WebFetch", { url: "https://example.com" }, options)).resolves.toEqual({
      behavior: "deny",
      message: READ_ONLY_DENIAL
    });
    expect(published).toEqual([{ type: "permission.denied", actorId: "hr-policy", tool: "WebFetch" }]);
  });
});
