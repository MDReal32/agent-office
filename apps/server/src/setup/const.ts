import type { PackageManager } from "./types/package-manager";

/**
 * The agents the office ships, relative to the office's root, which setup writes into the workspace.
 */
export const STARTING_AGENTS_PATH = "apps/server/starting-agents";

/**
 * A sign-in code GitHub never issued: answering it tells a known client ID and secret, which GitHub
 * refuses only for the code, from a wrong pair, which it refuses for the credentials.
 */
export const GITHUB_CHECK_CODE = "agent-office-setup-check";

export const GITHUB_CHECK_TIMEOUT_MS = 10_000;

export const GITHUB_CHECK_RESULT = {
  accepted: "accepted",
  refused: "refused"
} as const;

export const GITHUB_ACCEPTED_ERRORS = ["bad_verification_code"];

export const GITHUB_REFUSED_ERRORS = ["incorrect_client_credentials", "Not Found"];

export const DATABASE_IGNORE_LINES = ["# The agent office's database", "agent-office.db", "agent-office.db-*"];

export const START_COMMAND = "agent-office";

/**
 * Runs the office's copy installed in the workspace.
 */
export const LOCAL_START_COMMAND = "npx agent-office";

/**
 * Markers of a Node monorepo's root: pnpm's workspace file, or a `package.json` listing workspaces.
 */
export const PNPM_WORKSPACE_FILE = "pnpm-workspace.yaml";

export const PACKAGE_MANIFEST_FILE = "package.json";

/**
 * The `office.yml` setup writes into a folder that has none: the coordinator, which needs no agent
 * file of its own, and no rooms yet. Setup adds the GitHub organization it asks for.
 */
export const STARTING_OFFICE_CONFIG = `# How this workspace describes itself to the agent office, which reads it at start.
agents: .claude/agents

coordinator:
  agent: coordinator

rooms: {}
`;

export const CONFIRM_CHOICES = [
  { value: "yes", label: "Yes" },
  { value: "no", label: "No" }
] as const;

/**
 * Claude Code's checked-in settings, where the workspace enables the office's plugin, relative to its
 * root.
 */
export const CLAUDE_SETTINGS_FILE = ".claude/settings.json";

/**
 * This repository doubles as the plugin's marketplace, named like the plugin.
 */
export const PLUGIN_MARKETPLACE = "agent-office";

export const PLUGIN_ID = "agent-office@agent-office";

/**
 * The office's package, which provides the `agent-office` command: setup runs from it and installs it
 * into the workspace.
 */
export const OFFICE_PACKAGE_NAME = "@agent-office/cli";

/**
 * Installs another package than the one setup runs from, such as a packed file, instead of the same
 * version from the registry.
 */
export const OFFICE_PACKAGE_VARIABLE = "AGENT_OFFICE_PACKAGE";

export const OFFICE_SCRIPTS: Record<string, string> = {
  "agent-office": "agent-office",
  "agent-office:setup": "agent-office setup"
};

export const DEPENDENCIES_IGNORE_LINES = ["# Dependencies", "node_modules/"];

export const DEPENDENCIES_DIRECTORY = "node_modules";

/**
 * How to tell which package manager a workspace uses when its `package.json` doesn't say: by its
 * lockfile, npm when it has none.
 */
export const PACKAGE_MANAGER_LOCKFILES: [string, PackageManager][] = [
  ["yarn.lock", "yarn"],
  ["pnpm-lock.yaml", "pnpm"],
  ["bun.lock", "bun"],
  ["bun.lockb", "bun"],
  ["package-lock.json", "npm"]
];

export const ADD_DEV_DEPENDENCY_ARGS: Record<PackageManager, string[]> = {
  npm: ["install", "--save-dev"],
  yarn: ["add", "--dev"],
  pnpm: ["add", "--save-dev"],
  bun: ["add", "--dev"]
};

export const PACKAGE_MANAGERS: PackageManager[] = ["npm", "yarn", "pnpm", "bun"];
