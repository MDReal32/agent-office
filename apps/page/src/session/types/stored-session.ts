import type { OfficeSession } from "@example-org/office-api";

export type StoredSession = Pick<OfficeSession, "accessToken">;
