import { describe, expect, it } from "vitest";

import { findWorkspaceRoot } from "../../workspace/find-workspace-root";
import { agentNameOf } from "./agent-name-of";
import { readDepartmentRoles } from "./read-department-roles";
import { readPeople } from "./read-people";

describe("readPeople", () => {
  const workspaceRoot = findWorkspaceRoot(import.meta.dirname);
  const roleNames = readDepartmentRoles(workspaceRoot).map(agentNameOf);
  const people = readPeople(workspaceRoot, roleNames);

  it("finds a person for every department role in this workspace, PM's coordinator included", () => {
    expect(roleNames.filter(roleName => !people[roleName])).toEqual([]);
  });

  it("gives every person a name of their own", () => {
    const names = Object.values(people).map(person => person?.name);

    expect(new Set(names).size).toBe(names.length);
  });
});
