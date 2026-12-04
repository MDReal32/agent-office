import type { RosterAgent } from "@agent-office/api";

export const describeOfficeAgent = ({ id, department, person, description }: RosterAgent) =>
  `- ${id} (${person?.name ?? "not drawn"}, ${department ?? "no department"}): ${description}`;
