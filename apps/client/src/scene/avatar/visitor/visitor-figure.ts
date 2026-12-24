import { composeVisitorFigure } from "./compose-visitor-figure";
import { BUILT_IN_VISITORS } from "./const";

/**
 * The figure a lobby visitor is drawn as: its own for one of Claude Code's agents, otherwise one put
 * together from the visitor parts its name picks, so the same agent always looks the same.
 */
export const visitorFigure = (agentName: string) => BUILT_IN_VISITORS.get(agentName) ?? composeVisitorFigure(agentName);
