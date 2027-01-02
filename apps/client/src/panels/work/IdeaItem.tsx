import type { IdeaOverview } from "@agent-office/api";

import { ChatMarkdown } from "../markdown/ChatMarkdown";
import { IDEA_STATE_LABEL } from "./const";

interface IdeaItemProps {
  idea: IdeaOverview;
}

export const IdeaItem = ({ idea }: IdeaItemProps) => (
  <li className="wrap-anywhere rounded-xl border border-white/10 p-3 text-sm">
    <details>
      <summary className="cursor-pointer text-neutral-100">
        {idea.title}
        <span className="text-neutral-400 text-xs"> · {IDEA_STATE_LABEL[idea.state]}</span>
      </summary>
      <div className="mt-2 text-neutral-300">
        <ChatMarkdown text={idea.text} />
      </div>
    </details>
  </li>
);
