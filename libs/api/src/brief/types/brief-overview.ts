import type { BriefStudy } from "./brief-study";
import type { CompanyBrief } from "./company-brief";

export interface BriefOverview {
  brief: CompanyBrief | null;
  study: BriefStudy;
}
