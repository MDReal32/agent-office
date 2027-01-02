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

/** The repositories of the office home the tests start. */
export const HOME_REPOSITORIES = ["shop", "blog"];

/** Who answers the owner in an office home's chat: the master coordinator, or the one coordinator left. */
export const HOME_COORDINATOR = "coordinator";

/** Where an office home keeps the folder of a repository it disconnected, in the home. */
export const DISCONNECTED_FOLDER = ".state/disconnected";

/** What the coordinator says once the office page asks whether `name` leaves the office. */
export const describeAskedDisconnect = name =>
  `A window on the office page now asks the owner whether ${name} really leaves this office. Nothing changes before they say yes there, and nothing is deleted then: its folder is kept. The office tells them when it is out, so don't say it is.`;

/** What the owner hears once `name` is out, and its folder kept in `folder`. */
export const describeDisconnected = (name, folder) =>
  `${name} is out of the office. Its folder is kept in ${folder}. It is a complete git repository, with any unsaved changes and its .env files still in it. The office never deletes it, so delete it yourself when you no longer need it.`;

/** What the coordinator says to a disconnect of `name`, which isn't connected, while these are. */
export const describeNotConnected = (name, connected) =>
  connected.length > 0
    ? `No repository called “${name}” is connected to this office. Connected are: ${connected.join(", ")}.`
    : `No repository called “${name}” is connected to this office. No repository here can be disconnected.`;

/** What the coordinator says to a second disconnect while the office page still asks about `name`. */
export const describeUnanswered = name =>
  `The office page still asks about ${name}. Answer that window first, then tell me again.`;

/** What the try office's stand-in coordinator answers to `text`, which it only repeats. */
export const describeHeard = text => `This is a try office, so nobody really thinks here. I heard: “${text}”`;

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
