/**
 * What PM is given for a founder's message: the message as it is, or, when it addresses an agent
 * directly, the instruction to start that agent with it unchanged and say nothing itself, since the
 * agent's report reaches the chat under the agent's own name.
 */
export const toPmPrompt = (text: string, mentionedAgent: string | null) => {
  if (!mentionedAgent) {
    return text;
  }

  return [
    `The founder is talking to ${mentionedAgent} directly, not to you.`,
    `Start the ${mentionedAgent} agent with the Agent tool, give it the founder's message below as its prompt word for word, and do nothing else.`,
    "Don't answer the message yourself or add a reply after the agent finishes: its report reaches the founder in the chat on its own.",
    "",
    "The founder's message:",
    text
  ].join("\n");
};
