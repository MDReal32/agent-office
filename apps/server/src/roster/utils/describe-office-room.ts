import type { RosterRoom } from "@agent-office/api";

export const describeOfficeRoom = ({ id, departments }: RosterRoom) =>
  `- ${id}: ${departments.length > 0 ? departments.join(", ") : "no departments yet"}`;
