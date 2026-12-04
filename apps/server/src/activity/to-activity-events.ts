import { ACTIVITY_EVENT } from "./const";
import { mapPromptSubmitted } from "./mappers/map-prompt-submitted";
import { mapSubagentStopped } from "./mappers/map-subagent-stopped";
import { mapToolUsed } from "./mappers/map-tool-used";
import { mapTurnEnded } from "./mappers/map-turn-ended";
import type { Activity } from "./types/activity";
import type { ActivityContext } from "./types/activity-context";

/**
 * Turns one hook call from a Claude Code session outside the office into the office events it means.
 */
export const toActivityEvents = (activity: Activity, context: ActivityContext) => {
  switch (activity.hook_event_name) {
    case ACTIVITY_EVENT.promptSubmitted:
      return mapPromptSubmitted(activity, context);
    case ACTIVITY_EVENT.toolUsed:
      return mapToolUsed(activity, context);
    case ACTIVITY_EVENT.subagentStopped:
      return mapSubagentStopped(activity, context);
    case ACTIVITY_EVENT.turnStopped:
    case ACTIVITY_EVENT.turnFailed:
      return mapTurnEnded(activity, context);
  }
};
