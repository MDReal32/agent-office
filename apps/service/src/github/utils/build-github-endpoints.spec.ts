import { describe, expect, it } from "vitest";

import { buildGithubEndpoints } from "./build-github-endpoints";

describe("buildGithubEndpoints", () => {
  it("uses github.com's own API host", () => {
    expect(buildGithubEndpoints("github.com")).toEqual({
      authorizeUrl: "https://github.com/login/oauth/authorize",
      accessTokenUrl: "https://github.com/login/oauth/access_token",
      apiUrl: "https://api.github.com"
    });
  });

  it("uses a GitHub Enterprise Server's API path on its own host", () => {
    expect(buildGithubEndpoints("github.example.com")).toEqual({
      authorizeUrl: "https://github.example.com/login/oauth/authorize",
      accessTokenUrl: "https://github.example.com/login/oauth/access_token",
      apiUrl: "https://github.example.com/api/v3"
    });
  });
});
