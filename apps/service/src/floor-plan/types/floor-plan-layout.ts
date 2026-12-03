/**
 * How the workspace lays out its office: the agent people chat with, and the departments that share
 * a room, by room id, in the order they take their desks there.
 */
export interface FloorPlanLayout {
  coordinator: string;
  rooms: Record<string, string[]>;
}
