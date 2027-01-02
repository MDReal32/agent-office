import type { ProjectOverview, WorkOverview } from "@agent-office/api";

import { formatPercent } from "../../locale/format-percent";
import { PROJECT_STATE_CLASS, PROJECT_STATE_LABEL } from "./const";
import { FeatureItem } from "./FeatureItem";
import { IdeaItem } from "./IdeaItem";
import { listOpenFeatures } from "./list-open-features";

interface ProjectSectionProps {
  project: ProjectOverview;
  overview: WorkOverview;
}

export const ProjectSection = ({ project, overview }: ProjectSectionProps) => {
  const features = listOpenFeatures(overview.features, project.name);
  const ideas = overview.ideas.filter(idea => idea.project === project.name && idea.state === "open");
  const shipped = overview.features.filter(
    feature => feature.project === project.name && feature.state === "shipped"
  ).length;

  return (
    <section aria-label={project.name} className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-2">
        <h3 className="wrap-anywhere font-medium text-neutral-100">{project.name}</h3>
        <span className={`rounded-full px-2 py-0.5 text-xs ${PROJECT_STATE_CLASS[project.state]}`}>
          {PROJECT_STATE_LABEL[project.state]}
        </span>
        {project.isFirst && <span className="text-neutral-400 text-xs">goes first</span>}
        {project.usageShare !== null && (
          <span className="ml-auto text-neutral-400 text-xs tabular-nums" title="Of the office's own work in 7 days">
            {formatPercent(project.usageShare)} of usage
          </span>
        )}
      </div>
      {features.length === 0 && ideas.length === 0 && <p className="text-neutral-400 text-sm">Nothing to do.</p>}
      {features.length > 0 && (
        <ul className="flex flex-col gap-2">
          {features.map(feature => (
            <FeatureItem
              key={feature.id}
              feature={feature}
              tasks={overview.tasks.filter(({ featureId }) => featureId === feature.id)}
            />
          ))}
        </ul>
      )}
      {ideas.length > 0 && (
        <div className="flex flex-col gap-2">
          <h4 className="text-neutral-400 text-xs">Ideas</h4>
          <ul className="flex flex-col gap-2">
            {ideas.map(idea => (
              <IdeaItem key={idea.id} idea={idea} />
            ))}
          </ul>
        </div>
      )}
      {shipped > 0 && <p className="text-neutral-500 text-xs">{shipped} shipped</p>}
    </section>
  );
};
