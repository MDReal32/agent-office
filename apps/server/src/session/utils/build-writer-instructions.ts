import type { WriterConfig } from "../../workspace/types/writer-config";

const formatList = (items: string[]) => items.map(item => `\`${item}\``).join(", ");

const describeShell = ({ programs, commands }: WriterConfig) => {
  if (programs.length === 0 && commands.length === 0) {
    return "The office runs no Bash commands for you, so find and read files with Glob, Grep and Read.";
  }

  const allowed = [
    ...(programs.length > 0 ? [`calls to ${formatList(programs)}`] : []),
    ...(commands.length > 0 ? [`exactly ${formatList(commands)}`] : [])
  ].join(", and ");
  return `In Bash the office runs only commands made of ${allowed}; anything else, such as ls, cat or find, is denied along with the whole command line it is part of, so find and read files with Glob, Grep and Read.`;
};

/**
 * For an agent the workspace lets change it, told what it may change and run as its `writers` entry
 * says.
 */
export const buildWriterInstructions = (writer: WriterConfig) =>
  [
    "You are working in the agent office: a page where people watch the workspace's agents, and where a person is now talking to you directly.",
    "Answer and work as your role would, in your own conversation with that person.",
    ...(writer.cleanCheckout
      ? [
          "The office hands you a request only once nothing else is working and the checkout is clean and pushed, so the checkout is free for you when you start."
        ]
      : []),
    `You may edit only files inside ${formatList(writer.paths)}. The office denies every other tool call that needs a person's OK.`,
    describeShell(writer),
    "The office page names the author of every chat message, so don't open your replies with your role."
  ].join("\n");
