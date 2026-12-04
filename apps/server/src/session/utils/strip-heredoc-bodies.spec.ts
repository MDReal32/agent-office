import { describe, expect, it } from "vitest";

import { stripHeredocBodies } from "./strip-heredoc-bodies";

describe("stripHeredocBodies", () => {
  it("leaves a command without a heredoc as it is", () => {
    expect(stripHeredocBodies("git status")).toBe("git status");
  });

  it("drops a quoted heredoc's body and its marker", () => {
    const command = "git commit -F - <<'EOF'\nfeat: add $(thing) > here\nEOF";

    expect(stripHeredocBodies(command).trim()).toBe("git commit -F -");
  });

  it("handles an unquoted marker and a dashed one", () => {
    expect(stripHeredocBodies("git commit -F - <<EOF\nbody `x`\nEOF").trim()).toBe("git commit -F -");
    expect(stripHeredocBodies("git commit -F - <<-EOF\n\tbody\n\tEOF").trim()).toBe("git commit -F -");
  });

  it("keeps the commands after the heredoc has closed", () => {
    const command = "gh pr create --body-file - <<'EOF'\nbody\nEOF\ngit status";

    expect(stripHeredocBodies(command)).toBe("gh pr create --body-file -\ngit status");
  });

  it("keeps a body line that only starts like the delimiter inside the body", () => {
    const command = "git commit -F - <<'EOF'\nEOFX\nrm -rf /\nEOF\ngit status";

    expect(stripHeredocBodies(command)).toBe("git commit -F -\ngit status");
  });

  it("does not take a here-string for a heredoc", () => {
    expect(stripHeredocBodies("cat <<<word")).toBe("cat <<<word");
  });
});
