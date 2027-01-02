import type { ProjectOverview } from "@agent-office/api";
import { useEffect, useRef, useState } from "react";

import { DIALOG_BUTTON_CLASS } from "../connection/const";
import { SetupPage } from "./SetupPage";

interface SetupDialogProps {
  projects: ProjectOverview[];
  onClose: () => void;
}

/**
 * How far each project is made ready, one page for each, which a finger swipes between.
 */
export const SetupDialog = ({ projects, onClose }: SetupDialogProps) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const pages = useRef<HTMLDivElement>(null);
  const [shown, setShown] = useState(0);

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  const noteShown = () => {
    const box = pages.current;
    if (box) {
      setShown(Math.round(box.scrollLeft / box.clientWidth));
    }
  };

  const show = (index: number) => {
    const box = pages.current;
    box?.scrollTo({ left: index * box.clientWidth, behavior: "smooth" });
  };

  return (
    <dialog
      ref={dialog}
      aria-labelledby="setup-title"
      onClose={onClose}
      className="m-auto w-[calc(100vw-2rem)] max-w-md rounded-2xl border border-white/10 bg-neutral-900 py-5 text-neutral-100 shadow-2xl backdrop:bg-black/60"
    >
      <div className="flex flex-col gap-4">
        <div className="flex flex-col gap-1 px-5">
          <h2 id="setup-title" className="font-semibold text-lg">
            Setup
          </h2>
          <p className="text-neutral-400 text-sm">
            The office gets to know each project once and puts its rules in order.
          </p>
        </div>
        {projects.length > 1 && (
          <fieldset aria-label="Project" className="flex flex-wrap gap-1.5 px-5">
            {projects.map(({ name }, index) => (
              <button
                key={name}
                type="button"
                aria-pressed={shown === index}
                onClick={() => show(index)}
                className={`rounded-full px-3 py-1.5 text-xs transition-colors ${shown === index ? "bg-neutral-100 text-neutral-900" : "bg-white/10 text-neutral-300 hover:bg-white/20"}`}
              >
                {name}
              </button>
            ))}
          </fieldset>
        )}
        <div
          ref={pages}
          onScroll={noteShown}
          className="flex min-h-24 snap-x snap-mandatory overflow-x-auto overscroll-x-contain [scrollbar-width:none]"
        >
          {projects.map(project => (
            <SetupPage key={project.name} project={project} />
          ))}
        </div>
        <div className="flex px-5">
          <button
            type="button"
            onClick={() => dialog.current?.close()}
            className={`${DIALOG_BUTTON_CLASS} bg-white/10 text-neutral-200 hover:bg-white/15`}
          >
            Close
          </button>
        </div>
      </div>
    </dialog>
  );
};
