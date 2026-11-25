import type { StoredSession } from "./types/stored-session";

export const isOfficeSession = (value: unknown): value is StoredSession =>
  typeof value === "object" && value !== null && "accessToken" in value && typeof value.accessToken === "string";
