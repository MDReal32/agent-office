import type { FloorPlanLayout } from "../types/floor-plan-layout";

/**
 * A department listed under a shared room sits there; any other department has a room of its own.
 */
export const roomOfDepartment = ({ rooms }: FloorPlanLayout, department: string) =>
  Object.entries(rooms).find(([, departments]) => departments.includes(department))?.[0] ?? department;
