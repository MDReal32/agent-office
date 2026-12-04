import type { OfficeEventBus } from "../../events/office-event-bus.service";
import { toOfficeEvents } from "../../events/to-office-events";
import type { MappingContext } from "../../events/types/mapping-context";
import type { AgentSession } from "../types/agent-session";
import { publishSessionEvent } from "./publish-session-event";

/**
 * Draws everything a session reports until it ends, and passes on each session id Claude Code gives
 * it, so the caller can resume the session after a restart.
 */
export const relaySession = async (
  session: AgentSession,
  context: MappingContext,
  events: OfficeEventBus,
  onSessionId: (sessionId: string | undefined) => void
) => {
  for await (const message of session) {
    onSessionId(message.session_id);
    for (const event of toOfficeEvents(message, context)) {
      publishSessionEvent(events, event);
    }
  }
};
