import { join } from "node:path";

import { DEPARTMENTS_DIRECTORY, ROLES_DIRECTORY } from "../const";
import type { DepartmentRole } from "../types/department-role";
import { listDirectories } from "./list-directories";

export const readDepartmentRoles = (workspaceRoot: string) => {
  const departmentsDirectory = join(workspaceRoot, DEPARTMENTS_DIRECTORY);

  return listDirectories(departmentsDirectory).flatMap(department =>
    listDirectories(join(departmentsDirectory, department, ROLES_DIRECTORY)).map(
      role => ({ department, role }) satisfies DepartmentRole
    )
  );
};
