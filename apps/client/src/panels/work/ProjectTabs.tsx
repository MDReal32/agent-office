import type { ProjectOverview } from "@agent-office/api";

interface ProjectTabsProps {
  projects: ProjectOverview[];
  picked: string | null;
  onPick: (project: string | null) => void;
}

export const ProjectTabs = ({ projects, picked, onPick }: ProjectTabsProps) => (
  <fieldset aria-label="Project" className="flex flex-wrap gap-1.5">
    {[null, ...projects.map(({ name }) => name)].map(name => (
      <button
        key={name ?? ""}
        type="button"
        aria-pressed={picked === name}
        onClick={() => onPick(name)}
        className={`rounded-full px-3 py-1 text-xs transition-colors ${picked === name ? "bg-neutral-100 text-neutral-900" : "bg-white/10 text-neutral-300 hover:bg-white/20"}`}
      >
        {name ?? "All"}
      </button>
    ))}
  </fieldset>
);
