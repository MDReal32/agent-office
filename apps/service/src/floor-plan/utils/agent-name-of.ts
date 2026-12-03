import type { DepartmentRole } from "../types/department-role";

export const agentNameOf = ({ department, role, target }: DepartmentRole) =>
  target === null ? `${department}-${role}` : `${department}-${role}--${target}`;
