import { join } from "node:path";

import type { OfficeConfig } from "../../workspace/types/office-config";
import type { People } from "../types/people";
import { readPerson } from "./read-person";

/**
 * The people the office's occupants are played as, by occupant id: each agent's from its agent file,
 * and the coordinator's from its own person file when the workspace names one, since it may have no
 * agent file.
 */
export const readPeople = (
  workspaceRoot: string,
  { agents, coordinator }: Pick<OfficeConfig, "agents" | "coordinator">,
  agentNames: string[]
) => {
  const people: People = {};

  for (const agentName of agentNames) {
    const person = readPerson(join(workspaceRoot, agents, `${agentName}.md`));
    if (person) {
      people[agentName] = person;
    }
  }

  const coordinatorPerson = coordinator.person ? readPerson(join(workspaceRoot, coordinator.person)) : null;
  if (coordinatorPerson) {
    people[coordinator.agent] = coordinatorPerson;
  }

  return people;
};
