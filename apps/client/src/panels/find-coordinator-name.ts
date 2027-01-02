import type { OfficeState } from "../office-state/types/office-state";
import { findChatAuthor } from "./find-chat-author";
import { formatChatAuthor } from "./format-chat-author";

/**
 * What to call the coordinator, whom the chat writes to when a message names nobody.
 */
export const findCoordinatorName = (office: OfficeState) =>
  formatChatAuthor(office.coordinator, findChatAuthor(office, office.coordinator)).name;
