/** What the repository's agents still at work are waited for, which the office counts down while they save. */
export const describeWaiting = (runningAgents: number) => {
  if (runningAgents === 0) {
    return "None of its agents is at work any more.";
  }
  if (runningAgents === 1) {
    return "Waiting for 1 agent to save its work.";
  }

  return `Waiting for ${runningAgents} agents to save their work.`;
};
