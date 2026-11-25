import { HttpStatus } from "@nestjs/common";

const ACCESS_TOKEN_BY_CODE: Record<string, string> = {
  "member-code": "ghu_member",
  "outsider-code": "ghu_outsider"
};

const LOGIN_BY_TOKEN: Record<string, string> = {
  "Bearer ghu_member": "octocat"
};

const MEMBERSHIP_STATUS_BY_TOKEN: Record<string, number> = {
  "Bearer ghu_member": HttpStatus.OK,
  "Bearer ghu_outsider": HttpStatus.NOT_FOUND
};

/**
 * Stands in for GitHub in the e2e tests. `member-code` belongs to a member of the example-org
 * organization signed in to GitHub as `octocat`, `outsider-code` to someone outside it, `unreachable-code` acts as if GitHub were
 * down, and any other code is one GitHub refuses.
 */
export const answerAsGithub = async (url: URL | RequestInfo, init?: RequestInit) => {
  if (String(url) === "https://github.com/login/oauth/access_token") {
    const { code } = JSON.parse(String(init?.body));
    if (code === "unreachable-code") {
      throw new TypeError("fetch failed");
    }

    const accessToken = ACCESS_TOKEN_BY_CODE[code];
    return Response.json(accessToken ? { access_token: accessToken } : { error: "bad_verification_code" });
  }

  const authorization = new Headers(init?.headers).get("authorization") ?? "";
  const login = LOGIN_BY_TOKEN[authorization];
  if (String(url) === "https://api.github.com/user" && login) {
    return Response.json({ id: 583231, login });
  }

  const status = MEMBERSHIP_STATUS_BY_TOKEN[authorization] ?? HttpStatus.UNAUTHORIZED;
  return Response.json(status === HttpStatus.OK ? { state: "active" } : { message: "Not Found" }, { status });
};
