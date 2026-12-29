import type { AgentProposal } from "@agent-office/api";

import type { OfficeDock } from "../panels/dock/types/office-dock";

export const NO_PROPOSALS: AgentProposal[] = [];

/** The docks from left to right, as their icons stand in a phone's status bar. */
export const DOCK_ORDER: OfficeDock[] = ["roster", "brief", "work"];

export const OFFICE_PATH = "/";

export const SETTINGS_PATH = "/settings";
