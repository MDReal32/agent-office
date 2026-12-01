import type { Occupant } from "@example-org/office-api";

/**
 * Names each working actor the way the office shows it, by the person at its desk with its id beside
 * it, such as `Elvin (devops-engineer) is working`, and by its id alone when no person plays it.
 */
export const describeBusyActors = (actorIds: string[], occupants: Occupant[]) =>
  actorIds.map(actorId => {
    const person = occupants.find(occupant => occupant.id === actorId)?.person;
    return person ? `${person.name} (${actorId}) is working` : `${actorId} is working`;
  });
