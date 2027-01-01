import type { RepositoryDisconnection } from "@agent-office/api";

type DisconnectionLabels = Partial<Record<RepositoryDisconnection["state"], string>>;

export const DISCONNECTION_TITLE: Record<RepositoryDisconnection["state"], string> = {
  asked: "Disconnect this repository?",
  stopping: "Waiting for its agents…",
  disconnecting: "Disconnecting…",
  failed: "It couldn't be disconnected"
};

/** A state without a label has no such button: what is being taken out can be neither confirmed nor stopped. */
export const ACCEPT_LABEL: DisconnectionLabels = {
  asked: "Yes, disconnect it",
  failed: "Try again"
};

export const DECLINE_LABEL: DisconnectionLabels = {
  asked: "No",
  stopping: "Call it off",
  failed: "Close"
};

export const DISCONNECTION_WARNINGS = [
  "The agents at work will save and stop, and the repository's agents leave the office.",
  "Every program running in its folder is ended, also one you started there yourself."
];

export const CALL_OFF_NOTE = "Nothing on disk has changed yet. If you call it off, the repository's work goes on.";

export const DISCONNECTING_NOTE =
  "The repository is being taken out of the office. This window closes when that is done.";

export const PUT_BACK_NOTE = "Everything was put back, and the repository keeps working.";
