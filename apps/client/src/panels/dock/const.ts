export const DOCK_OPEN_WIDTH_CLASS = "w-[min(26rem,calc(100vw-2rem))]";

/**
 * Wide enough for a form with a chat beside it, or a long text.
 */
export const DOCK_WIDE_WIDTH_CLASS = "w-[min(50rem,calc(100vw-2rem))]";

/**
 * Beside the status bar the card widens and grows down from its icon in the same time, and its contents
 * fade in only once it has room, but leave at once when it closes. Hidden, they take no clicks or focus.
 */
export const DOCK_SIZE_TRANSITION_CLASS = "duration-300 ease-out motion-reduce:transition-none";

export const DOCK_CONTENT_SHOWN_CLASS = "beside:visible beside:opacity-100 beside:delay-200 beside:duration-200";

export const DOCK_CONTENT_HIDDEN_CLASS = "beside:invisible beside:opacity-0 beside:duration-100";

/**
 * On a phone the dock itself is no card: its icon stays in the status bar and its panel is a card of its
 * own below it. Nothing in it may be positioned or filtered, so that both find their place in the office
 * page.
 */
export const DOCK_PHONE_CLASS =
  "phone:static phone:min-h-0 phone:w-auto phone:overflow-visible phone:border-0 phone:bg-transparent phone:shadow-none phone:backdrop-filter-none phone:transition-none";

/** The icons' places in the status bar on a phone, counted from its right end. */
export const DOCK_ICON_PLACE_CLASS =
  "[--dock-icon-place:0rem] nth-last-2:[--dock-icon-place:2.5rem] nth-last-3:[--dock-icon-place:5rem]";

/** The panel's card on a phone. All of them share one place, so one fades out where the next fades in. */
export const DOCK_PHONE_CARD_CLASS =
  "phone:absolute phone:inset-x-0 phone:grid-rows-[1fr] phone:overflow-hidden phone:rounded-xl phone:border phone:border-white/10 phone:bg-neutral-900/95 phone:shadow-2xl phone:shadow-black/40 phone:backdrop-blur phone:transition-[opacity,translate,visibility]";

export const DOCK_PHONE_CARD_SHOWN_CLASS = "phone:visible phone:translate-y-0 phone:opacity-100 phone:duration-200";

export const DOCK_PHONE_CARD_HIDDEN_CLASS =
  "phone:pointer-events-none phone:invisible phone:-translate-y-2 phone:opacity-0 phone:duration-100";

/**
 * A panel ends above the chat's field, with room for the status bar on a phone and elsewhere for the
 * other docks' icons where they stand below each other. Its height is a share of the office page, which
 * is shorter than the screen while a notice stands above it.
 */
export const DOCK_SCROLL_CLASS =
  "flex max-h-[calc(100cqh-13.75rem)] flex-col gap-4 overflow-y-auto p-4 beside:max-h-[min(80cqh,calc(100cqh-13.25rem))]";

export const DOCK_FORM_HEIGHT_CLASS =
  "h-[min(calc(100cqh-13.75rem),46rem)] beside:h-[min(80cqh,calc(100cqh-13.25rem),46rem)]";
