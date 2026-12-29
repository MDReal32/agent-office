export const DOCK_OPEN_WIDTH_CLASS = "w-[min(26rem,calc(100vw-2rem))]";

/**
 * Wide enough for a form with a chat beside it, or a long text.
 */
export const DOCK_WIDE_WIDTH_CLASS = "w-[min(50rem,calc(100vw-2rem))]";

/**
 * The card widens and grows down from its icon in the same time, and its contents fade in only once it
 * has room, but leave at once when it closes. Hidden, they take no clicks or focus.
 */
export const DOCK_SIZE_TRANSITION_CLASS = "duration-300 ease-out motion-reduce:transition-none";

export const DOCK_CONTENT_SHOWN_CLASS = "visible opacity-100 delay-200 duration-200";

export const DOCK_CONTENT_HIDDEN_CLASS = "invisible opacity-0 duration-100";

/**
 * On a phone a closed dock is a plain icon in the status bar, and gives way to the one that is open.
 */
export const DOCK_CLOSED_CLASS =
  "phone:border-transparent phone:bg-transparent phone:shadow-none phone:backdrop-blur-none phone:group-has-data-open/docks:hidden";

/**
 * A panel ends above the chat's field, with room for the other docks' icons where they stand below each
 * other. Its height is a share of the office page, which is shorter than the screen while a notice stands
 * above it.
 */
export const DOCK_SCROLL_CLASS =
  "flex max-h-[calc(100cqh-7.25rem)] flex-col gap-4 overflow-y-auto p-4 beside:max-h-[min(80cqh,calc(100cqh-13.25rem))]";

export const DOCK_FORM_HEIGHT_CLASS =
  "h-[min(calc(100cqh-7.25rem),46rem)] beside:h-[min(80cqh,calc(100cqh-13.25rem),46rem)]";
