import { AGENT_MODELS } from "@agent-office/api";

/**
 * The models an agent's form offers: the ones Claude Code names by an alias, and before them the model
 * the agent has when it is another, such as a full model id.
 */
export const listModelChoices = (model: string | null) => {
  const isOther = model !== null && !AGENT_MODELS.some(alias => alias === model);

  return isOther ? [model, ...AGENT_MODELS] : [...AGENT_MODELS];
};
