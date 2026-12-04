import { AGENT_DRAFT_AUTHOR, type AgentDraftMessage } from "@agent-office/api";

interface ChatMessageProps {
  message: AgentDraftMessage;
}

export const ChatMessage = ({ message }: ChatMessageProps) =>
  message.author === AGENT_DRAFT_AUTHOR.founder ? (
    <p className="ml-6 self-end rounded-2xl rounded-br-md bg-sky-600/80 px-3 py-1.5 text-xs whitespace-pre-wrap text-white">
      {message.text}
    </p>
  ) : (
    <p className="mr-6 self-start rounded-2xl rounded-bl-md bg-white/10 px-3 py-1.5 text-xs whitespace-pre-wrap text-neutral-100">
      {message.text}
    </p>
  );
