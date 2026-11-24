import { describe, expect, it } from "vitest";

import { stripRoleSignature } from "./strip-role-signature";

describe("stripRoleSignature", () => {
  it("drops the role an agent opens its message with", () => {
    expect(stripRoleSignature("🤖 PM coordinator: The agent found nine folders.")).toBe(
      "The agent found nine folders."
    );
  });

  it("drops the line break after a signature that stands on its own line", () => {
    expect(stripRoleSignature("🤖 DevOps engineer:\n**Asked:** sync the file")).toBe("**Asked:** sync the file");
  });

  it("keeps the title a template puts after the signature", () => {
    expect(stripRoleSignature("🤖 QA e2e: Passed for LMG-140, attempt 1\n\nAll green.")).toBe(
      "Passed for LMG-140, attempt 1\n\nAll green."
    );
  });

  it("leaves a message without a signature as it is", () => {
    expect(stripRoleSignature("Folders: architect, ba")).toBe("Folders: architect, ba");
  });

  it("leaves a robot that appears later in the message alone", () => {
    expect(stripRoleSignature("Say hi to 🤖 BA assistant: later")).toBe("Say hi to 🤖 BA assistant: later");
  });
});
