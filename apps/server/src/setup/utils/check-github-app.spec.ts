import { afterEach, describe, expect, it, vi } from "vitest";

import { GithubCheckFailedError } from "../errors/github-check-failed.error";
import { checkGithubApp } from "./check-github-app";

const answerWith = (body: unknown, status = 200) => vi.fn(async () => Response.json(body, { status }));

describe("checkGithubApp", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("accepts a pair GitHub refuses only for the made-up code, asking the host's own token endpoint", async () => {
    const fetchMock = answerWith({ error: "bad_verification_code" });
    vi.stubGlobal("fetch", fetchMock);

    await expect(
      checkGithubApp("github.example.com", { githubClientId: "Iv1.id", githubClientSecret: "secret" })
    ).resolves.toBe("accepted");
    expect(fetchMock).toHaveBeenCalledWith("https://github.example.com/login/oauth/access_token", expect.anything());
  });

  it.each([{ error: "incorrect_client_credentials" }, { error: "Not Found" }])("refuses %o", async body => {
    vi.stubGlobal("fetch", answerWith(body));

    await expect(checkGithubApp("github.com", { githubClientId: "Iv1.id", githubClientSecret: "x" })).resolves.toBe(
      "refused"
    );
  });

  it("fails on an answer it doesn't know, and on an unreachable host", async () => {
    vi.stubGlobal("fetch", answerWith({ error: "something_else" }, 500));
    await expect(checkGithubApp("github.com", { githubClientId: "a", githubClientSecret: "b" })).rejects.toThrow(
      GithubCheckFailedError
    );

    vi.stubGlobal(
      "fetch",
      vi.fn(async () => {
        throw new TypeError("fetch failed");
      })
    );
    await expect(checkGithubApp("github.com", { githubClientId: "a", githubClientSecret: "b" })).rejects.toThrow(
      GithubCheckFailedError
    );
  });
});
