/**
 * How many past events a page that connects late is sent first. The office keeps no history beyond
 * this until it stores its event log.
 */
export const EVENT_REPLAY_LIMIT = 2000;
