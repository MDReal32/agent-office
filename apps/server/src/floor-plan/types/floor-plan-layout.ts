/**
 * The workspace's rooms, by room id, each with the departments it holds, in the order they take their
 * desks there.
 */
export interface FloorPlanLayout {
  rooms: Record<string, string[]>;
}
