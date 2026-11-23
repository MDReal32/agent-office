import type { AdminSession } from "./types/admin-session";

export const isAdminSession = (value: unknown): value is AdminSession =>
  typeof value === "object" &&
  value !== null &&
  "accessToken" in value &&
  typeof value.accessToken === "string" &&
  "refreshToken" in value &&
  typeof value.refreshToken === "string";
