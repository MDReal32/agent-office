import type { ReactNode } from "react";

import { FLOATING_CARD_CLASS } from "./const";

interface IconButtonProps {
  name: string;
  icon: ReactNode;
  onClick: () => void;
}

export const IconButton = ({ name, icon, onClick }: IconButtonProps) => (
  <button
    type="button"
    onClick={onClick}
    aria-label={name}
    title={name}
    className={`${FLOATING_CARD_CLASS} flex size-10 shrink-0 items-center justify-center rounded-xl text-neutral-300 transition-colors hover:text-neutral-100`}
  >
    {icon}
  </button>
);
