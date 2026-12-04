import { SettingsInvalidError } from "../settings/errors/settings-invalid.error";
import { OfficeConfigInvalidError } from "../workspace/errors/office-config-invalid.error";
import { WorkspaceNotFoundError } from "../workspace/errors/workspace-not-found.error";
import { SetupUnfinishedError } from "./errors/setup-unfinished.error";

/**
 * Starts the office without opening it in the browser, for a server or a restart.
 */
export const NO_OPEN_FLAG = "--no-open";

/**
 * Why the office may refuse to start, each said in one line to the person who started it instead of
 * as a stack trace.
 */
export const START_REFUSALS = [
  WorkspaceNotFoundError,
  OfficeConfigInvalidError,
  SettingsInvalidError,
  SetupUnfinishedError
];
