import type { OfficeSession } from "@agent-office/api";

export type StoredSession = Pick<OfficeSession, "accessToken"> & Partial<Pick<OfficeSession, "superadmin">>;
