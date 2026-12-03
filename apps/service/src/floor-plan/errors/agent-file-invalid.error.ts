export class AgentFileInvalidError extends Error {
  constructor(path: string, reason: string) {
    super(`the agent file ${path} is not valid: ${reason}`);
    this.name = "AgentFileInvalidError";
  }
}
