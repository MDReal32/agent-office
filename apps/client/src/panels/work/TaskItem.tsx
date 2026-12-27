import type { TaskOverview } from "@agent-office/api";

import { TASK_DOT_CLASS } from "./const";
import { describeTask } from "./describe-task";

interface TaskItemProps {
  task: TaskOverview;
}

export const TaskItem = ({ task }: TaskItemProps) => (
  <li className="flex gap-2 text-xs">
    <span aria-hidden className={`mt-1 size-2 shrink-0 rounded-full ${TASK_DOT_CLASS[task.state]}`} />
    <div>
      <p className="text-neutral-300">
        {task.pullRequestUrl ? (
          <a href={task.pullRequestUrl} target="_blank" rel="noreferrer" className="underline underline-offset-2">
            {task.title}
          </a>
        ) : (
          task.title
        )}
        <span className="text-neutral-500"> · {describeTask(task)}</span>
      </p>
      {task.reason && <p className="text-red-300">{task.reason}</p>}
    </div>
  </li>
);
