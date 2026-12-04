import { GITHUB_COM_HOST } from "../github/const";

export const OFFICE_SETTINGS = Symbol("OFFICE_SETTINGS");

/**
 * Where the office runs when setup hasn't said: it serves the page and the API there, on one port,
 * and GitHub sends people back there after sign-in.
 */
export const DEFAULT_OFFICE_URL = "http://localhost:3500";

export const DEFAULT_GITHUB_HOST = GITHUB_COM_HOST;

export const CLAUDE_CREDENTIAL = {
  login: "login",
  token: "token"
} as const;

export const SETTING_NAMES = {
  officeUrl: "office_url",
  githubHost: "github_host",
  githubClientId: "github_client_id",
  githubClientSecret: "github_client_secret",
  claudeCredential: "claude_credential",
  claudeToken: "claude_token"
} as const;

export const SETTING_KEYS = Object.keys(SETTING_NAMES) as (keyof typeof SETTING_NAMES)[];

/**
 * The environment variables that override a saved setting, for a server deployment. They carry the
 * office's own prefix, so they never collide with the workspace's own settings of the same kind.
 */
export const SETTING_OVERRIDE_VARIABLES = {
  officeUrl: "AGENT_OFFICE_URL",
  githubHost: "AGENT_OFFICE_GITHUB_HOST",
  githubClientId: "AGENT_OFFICE_GITHUB_CLIENT_ID",
  githubClientSecret: "AGENT_OFFICE_GITHUB_CLIENT_SECRET",
  claudeToken: "AGENT_OFFICE_CLAUDE_TOKEN"
} as const;
