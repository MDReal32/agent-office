import type { BriefRepository } from "./brief-repository";
import type { BriefStudy } from "./brief-study";
import type { CompanyBrief } from "./company-brief";

/** One repository's brief, null while it has none, and every repository there is. */
export interface BriefOverview {
  repository: string;
  brief: CompanyBrief | null;
  study: BriefStudy;
  repositories: BriefRepository[];
}
