import type { Person } from "@example-org/office-api";

export type People = Partial<Record<string, Person>>;
