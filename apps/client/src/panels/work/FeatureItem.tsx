import type { FeatureOverview, TaskOverview } from "@agent-office/api";

import { FEATURE_STATE_LABEL } from "./const";
import { TaskItem } from "./TaskItem";

interface FeatureItemProps {
  feature: FeatureOverview;
  tasks: TaskOverview[];
}

export const FeatureItem = ({ feature, tasks }: FeatureItemProps) => (
  <li className="wrap-anywhere rounded-xl border border-white/10 bg-neutral-800/60 p-3 text-sm">
    <p className="text-neutral-100">{feature.title}</p>
    <p className="text-neutral-400 text-xs">{FEATURE_STATE_LABEL[feature.state]}</p>
    {feature.reason && <p className="mt-1 text-red-300 text-xs">{feature.reason}</p>}
    {tasks.length > 0 && (
      <ul className="mt-2 flex flex-col gap-1.5">
        {tasks.map(task => (
          <TaskItem key={task.id} task={task} />
        ))}
      </ul>
    )}
  </li>
);
