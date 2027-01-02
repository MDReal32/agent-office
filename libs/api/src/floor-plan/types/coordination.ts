/**
 * What a coordinator coordinates: the repository of that name, or the office itself. The master
 * coordinator stands above the coordinators of a home's repositories and is the one who talks with people.
 */
export interface Coordination {
  repository: string | null;
  isMaster: boolean;
}
