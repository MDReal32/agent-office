import type { BriefRepository } from "@agent-office/api";

/** A repository's name with what a person has to know before picking it. */
export const describeRepository = ({ name, written, study }: BriefRepository) => {
  if (study.status === "running") {
    return `${name} (being studied)`;
  }
  if (study.status === "waiting") {
    return `${name} (waits for its study)`;
  }
  if (study.status === "failed") {
    return `${name} (the study failed)`;
  }

  return written ? name : `${name} (no brief yet)`;
};
