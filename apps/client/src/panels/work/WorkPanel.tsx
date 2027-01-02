import type { WorkOverview } from "@agent-office/api";
import { useState } from "react";

import { DOCK_SCROLL_CLASS } from "../dock/const";
import { PanelHeader } from "../dock/PanelHeader";
import { ProjectSection } from "./ProjectSection";
import { ProjectTabs } from "./ProjectTabs";

interface WorkPanelProps {
  overview: WorkOverview;
  error: string | null;
}

/**
 * Every project's tasks and ideas, or one project's.
 */
export const WorkPanel = ({ overview, error }: WorkPanelProps) => {
  const [picked, setPicked] = useState<string | null>(null);
  const { projects } = overview;
  const project = projects.find(({ name }) => name === picked);
  const shown = project ? [project] : projects;

  return (
    <div className={DOCK_SCROLL_CLASS}>
      <PanelHeader
        title="Work"
        note={overview.isPaused ? "The office is paused." : "What the office works on by itself."}
      />
      {error && <p className="wrap-anywhere text-red-400 text-sm">{error}</p>}
      {projects.length > 1 && <ProjectTabs projects={projects} picked={project?.name ?? null} onPick={setPicked} />}
      {shown.map(entry => (
        <ProjectSection key={entry.name} project={entry} overview={overview} />
      ))}
    </div>
  );
};
