import { join } from "node:path";

import { AGENTS_DIRECTORY, PM_OCCUPANT, PM_PERSON_FILE } from "../const";
import type { People } from "../types/people";
import { readPerson } from "./read-person";

/**
 * The people the office's occupants are played as, by occupant id: each agent's from its agent file,
 * and PM's coordinator's from its role's README, since it has no agent file.
 */
export const readPeople = (workspaceRoot: string, agentNames: string[]) => {
  const people: People = {};

  for (const agentName of agentNames) {
    const person = readPerson(join(workspaceRoot, AGENTS_DIRECTORY, `${agentName}.md`));
    if (person) {
      people[agentName] = person;
    }
  }

  const pmPerson = readPerson(join(workspaceRoot, PM_PERSON_FILE));
  if (pmPerson) {
    people[PM_OCCUPANT.id] = pmPerson;
  }

  return people;
};
