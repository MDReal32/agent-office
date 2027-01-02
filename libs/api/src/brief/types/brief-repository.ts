import type { BriefStudy } from "./brief-study";

/** A repository to choose, and how its brief stands. */
export interface BriefRepository {
  name: string;
  written: boolean;
  study: BriefStudy;
}
