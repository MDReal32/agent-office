import { TARGET_SEPARATOR } from "./const";

/**
 * Splits an agent's id at its target, so `ba-assistant--store` is `ba-assistant` and `store`. The
 * target is null for a base role.
 */
export const splitAgentTarget = (id: string) => {
  const separatorAt = id.indexOf(TARGET_SEPARATOR);
  if (separatorAt === -1) {
    return { base: id, target: null };
  }

  return { base: id.slice(0, separatorAt), target: id.slice(separatorAt + TARGET_SEPARATOR.length) };
};
