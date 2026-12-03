import { join } from "node:path";

import { ROLES_DIRECTORY, TARGETS_DIRECTORY } from "../const";
import type { DepartmentRole } from "../types/department-role";
import { listDirectories } from "./list-directories";

/**
 * `departmentsPath` is the workspace's departments folder, relative to its root.
 */
export const readDepartmentRoles = (workspaceRoot: string, departmentsPath: string) => {
  const departmentsDirectory = join(workspaceRoot, departmentsPath);

  return listDirectories(departmentsDirectory).flatMap(department => {
    const rolesDirectory = join(departmentsDirectory, department, ROLES_DIRECTORY);

    return listDirectories(rolesDirectory).flatMap(role => [
      { department, role, target: null } satisfies DepartmentRole,
      ...listDirectories(join(rolesDirectory, role, TARGETS_DIRECTORY)).map(
        target => ({ department, role, target }) satisfies DepartmentRole
      )
    ]);
  });
};
