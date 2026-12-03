import type { HireChange } from "./hire-change";

export interface HirePromptContext {
  change: HireChange;
  baseBranch: string;
}
