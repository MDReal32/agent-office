import type { FloorPlanLayout } from "../types/floor-plan-layout";

/**
 * The room that holds a department, or null when no room lists it.
 */
export const roomOfDepartment = ({ rooms }: FloorPlanLayout, department: string) =>
  Object.entries(rooms).find(([, departments]) => departments.includes(department))?.[0] ?? null;
