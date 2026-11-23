/**
 * A department room holds that department's roles, the founders' room holds people, and the lobby
 * holds every agent that belongs to no department, such as Claude Code's own Explore.
 */
export interface Room {
  id: string;
  kind: "department" | "founders" | "lobby";
}
