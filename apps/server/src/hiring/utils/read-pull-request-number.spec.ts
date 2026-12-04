import { describe, expect, it } from "vitest";

import { HireFailedException } from "../exceptions/hire-failed.exception";
import { readPullRequestNumber } from "./read-pull-request-number";

describe("readPullRequestNumber", () => {
  it("reads the number from a pull request's link", () => {
    expect(readPullRequestNumber("https://github.com/example-org/workspace/pull/42")).toBe(42);
  });

  it("refuses anything else", () => {
    expect(() => readPullRequestNumber("Warning: 1 uncommitted change")).toThrow(HireFailedException);
  });
});
