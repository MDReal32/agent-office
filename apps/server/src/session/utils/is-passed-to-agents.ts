import { AGENT_ENVIRONMENT_NAMES, AGENT_ENVIRONMENT_PREFIXES } from "../const";

/**
 * Compared in upper case, since Windows treats `Path` and `PATH` as the same variable.
 */
export const isPassedToAgents = (variableName: string) => {
  const upperName = variableName.toUpperCase();

  return (
    AGENT_ENVIRONMENT_NAMES.includes(upperName) ||
    AGENT_ENVIRONMENT_PREFIXES.some(prefix => upperName.startsWith(prefix))
  );
};
