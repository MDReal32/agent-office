/**
 * `target` is the product, app, library or area a role's version is made for, and null for the base
 * role.
 */
export interface DepartmentRole {
  department: string;
  role: string;
  target: string | null;
}
