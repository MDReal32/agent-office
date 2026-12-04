import type { EventsAction } from "./events-action";
import type { ResetAction } from "./reset-action";

/**
 * The page's state is rebuilt on every connection: a reset starts again from the floor plan, and the
 * replayed and live events then arrive in batches, one per chunk the stream delivers.
 */
export type OfficeAction = ResetAction | EventsAction;
