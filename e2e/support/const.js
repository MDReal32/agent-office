import { join } from "node:path";

export const REPOSITORY_ROOT = join(import.meta.dirname, "..", "..");

export const OFFICE_EXECUTABLE = join(REPOSITORY_ROOT, "dist", "target", "debug", "agent-office");

/** The workspace the server's own tests use. */
export const EXAMPLE_WORKSPACE = join(REPOSITORY_ROOT, "apps", "server", "src", "testing", "workspace");

export const OFFICE_API = "/api/office/v1";

/** How many ports after `PORT` belong to whoever runs the tests. */
export const OWN_PORTS = 10;

export const STOP_LIMIT_MS = 10_000;

export const ANSWER_LIMIT_MS = 20_000;

export const POLL_MS = 100;

/** How long the office gets to say something it shouldn't. */
export const QUIET_MS = 2_000;

/** Who answers the owner in the office's chat. */
export const COORDINATOR = "pm-coordinator";

/** The most characters the office takes in one message. */
export const LONGEST_MESSAGE = 20_000;

/** Every phrase that has the office clean its Discord server. */
export const CLEAN_PHRASES = [
  "clean the server",
  "clean server",
  "clean up the server",
  "clean discord",
  "clean up discord",
  "clean the discord server",
  "clean up the discord server",
  "почисти сервер",
  "очисти сервер",
  "почисти дискорд",
  "очисти дискорд",
  "serveri təmizlə",
  "server təmizlə",
  "discordu təmizlə"
];

export const NO_DISCORD_ANSWER = "Discord isn't connected in this run, so there is nothing to clean.";

/** What the office says to anything that needs a model while it can't see how much of the plan is used. */
export const LIMIT_ANSWER =
  "I have to think about that, and our Claude limit is used up for now. I'll answer as soon as it's free again. “status”, “pause” and “project: what you want” work right away.";
