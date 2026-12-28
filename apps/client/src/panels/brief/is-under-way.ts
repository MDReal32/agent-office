import type { BriefRepository } from "@agent-office/api";

/** Whether a repository's study runs or waits, so asking for it again would do nothing. */
export const isUnderWay = ({ study }: Pick<BriefRepository, "study">) =>
  study.status === "running" || study.status === "waiting";
