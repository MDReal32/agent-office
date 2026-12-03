import type { Person } from "../../floor-plan/types/person";

/**
 * An agent as its file describes it. `model` is null when the agent uses the session's model, `tools`
 * is empty when it may use every tool, and `instructions` is the file's text below its frontmatter.
 */
export interface RosterAgent {
  id: string;
  description: string;
  department: string | null;
  model: string | null;
  tools: string[];
  person: Person | null;
  instructions: string;
}
