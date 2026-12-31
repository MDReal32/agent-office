import type { AgentProposedEvent } from "./agent-proposed-event";
import type { BriefChangedEvent } from "./brief-changed-event";
import type { ChatDeltaEvent } from "./chat-delta-event";
import type { ChatMessageEvent } from "./chat-message-event";
import type { ChatRestoredEvent } from "./chat-restored-event";
import type { ConnectionChangedEvent } from "./connection-changed-event";
import type { DisconnectionChangedEvent } from "./disconnection-changed-event";
import type { FloorPlanChangedEvent } from "./floor-plan-changed-event";
import type { OccupantArrivedEvent } from "./occupant-arrived-event";
import type { OccupantLeftEvent } from "./occupant-left-event";
import type { PermissionDeniedEvent } from "./permission-denied-event";
import type { PlanUpdatedEvent } from "./plan-updated-event";
import type { PresenceChangedEvent } from "./presence-changed-event";
import type { SessionEndedEvent } from "./session-ended-event";
import type { TurnFinishedEvent } from "./turn-finished-event";
import type { WorkFinishedEvent } from "./work-finished-event";
import type { WorkProgressedEvent } from "./work-progressed-event";
import type { WorkStartedEvent } from "./work-started-event";
import type { WorkToolEvent } from "./work-tool-event";

/**
 * Everything the page draws. Every event that something did names its actor by occupant id, so a
 * person and an agent differ only in their occupant, never in the events they cause.
 */
export type OfficeEvent =
  | OccupantArrivedEvent
  | OccupantLeftEvent
  | FloorPlanChangedEvent
  | AgentProposedEvent
  | BriefChangedEvent
  | ConnectionChangedEvent
  | DisconnectionChangedEvent
  | ChatMessageEvent
  | ChatRestoredEvent
  | ChatDeltaEvent
  | WorkStartedEvent
  | WorkToolEvent
  | WorkProgressedEvent
  | WorkFinishedEvent
  | PermissionDeniedEvent
  | TurnFinishedEvent
  | SessionEndedEvent
  | PlanUpdatedEvent
  | PresenceChangedEvent;
