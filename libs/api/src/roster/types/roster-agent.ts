import type { Person } from "../../floor-plan/types/person";
import type { AgentEffort } from "./agent-effort";

/**
 * An agent as its file describes it. `model` is null when the agent uses the session's model,
 * `backupModel` the one it goes on with when that is unavailable or its limit is reached, `effort` null
 * for the model's own default, `tools` is empty when it may use every tool, and `instructions` is the file's text below its frontmatter.
 */
export interface RosterAgent {
  id: string;
  description: string;
  department: string | null;
  model: string | null;
  backupModel: string | null;
  effort: AgentEffort | null;
  tools: string[];
  person: Person | null;
  instructions: string;
}
