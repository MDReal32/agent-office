import { describe, expect, it } from "vitest";

import { withOfficeScripts } from "./with-office-scripts";

describe("withOfficeScripts", () => {
  it("adds the office's scripts and keeps the workspace's own of the same name", () => {
    const { manifest, added } = withOfficeScripts({
      name: "app",
      scripts: { build: "vite build", "agent-office": "custom" }
    });

    expect(added).toEqual(["agent-office:setup"]);
    expect(manifest).toEqual({
      name: "app",
      scripts: { build: "vite build", "agent-office": "custom", "agent-office:setup": "agent-office setup" }
    });
  });
});
