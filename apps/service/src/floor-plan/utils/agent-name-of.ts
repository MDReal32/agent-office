import type { DepartmentRole } from "../types/department-role";

export const agentNameOf = ({ department, role }: DepartmentRole) => `${department}-${role}`;
