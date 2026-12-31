import { FLOATING_CARD_CLASS } from "../const";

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
 * On a phone the status bar is a card that grows to 60 % of the page and shows the open panel below the
 * limits. Elsewhere it is no box at all: the status bar and the docks stand in the page's corners.
 */
export const STATUS_CARD_CLASS = `${FLOATING_CARD_CLASS} group/card relative flex w-full flex-col overflow-clip rounded-xl transition-[min-height] duration-300 ease-out motion-reduce:transition-none beside:contents`;

export const STATUS_CARD_OPEN_CLASS = "min-h-[60cqh]";

/** Just under the status bar's own height, so the card starts to move at once. */
export const STATUS_CARD_CLOSED_CLASS = "min-h-22";

/**
 * On a phone the panels stand side by side below the status bar, in the room the card has left, and
 * `--dock-swipes` says that a finger may swipe between them.
 */
export const DOCK_GROUP_CLASS =
  "min-h-0 beside:pointer-events-none beside:flex beside:shrink-0 beside:flex-col beside:items-end beside:gap-3 phone:flex phone:grow phone:basis-0 phone:[--dock-swipes:1] has-data-setup-icon:[--setup-room:3.25rem]";

/** The icons' places in the status bar on a phone, counted from its right end. */
export const DOCK_ICON_PLACE_CLASS =
  "[--dock-icon-place:0rem] nth-last-2:[--dock-icon-place:2.5rem] nth-last-3:[--dock-icon-place:5rem] nth-last-4:[--dock-icon-place:7.5rem]";

export const DOCK_ICON_CLASS =
  "pointer-events-auto absolute top-0 right-0 z-10 flex size-10 items-center justify-center rounded-xl transition-colors hover:text-neutral-100 phone:right-(--dock-icon-place) phone:bg-clip-content phone:p-1";

/** The panels' places in a phone's card, counted from its left. */
export const DOCK_INDEX_CLASS = "[--dock-index:0] nth-2:[--dock-index:1] nth-3:[--dock-index:2]";

/**
 * Every panel but the shown one waits right beside it, so any other comes in as a neighbour does and none
 * passes in between. One that isn't shown takes no clicks or focus, but stays to be seen until it has left. Each has its full
 * height from the start, the open card's less the status bar's, so nothing in it is laid out again while
 * the card grows. A finger moves them by `transform`, at once and with its neighbours to be seen, and from
 * where it lets go they go on to their places.
 */
export const DOCK_PHONE_PANEL_CLASS =
  "phone:h-[calc(60cqh-5.625rem)] phone:w-full phone:shrink-0 phone:contain-strict phone:grid-rows-[minmax(0,1fr)] phone:border-white/10 phone:border-t phone:[transition:translate_var(--dock-swipe)_ease-out,transform_300ms_ease-out,visibility_300ms] phone:data-swiping:visible phone:data-swiping:[transition:none] phone:[translate:calc(100%*(clamp(-1,var(--dock-index)-var(--dock-shown),1)-var(--dock-index)))] phone:motion-reduce:[transition:none]";

/**
 * Beside the status bar a panel ends above the chat's field, with room for the other docks' icons where
 * they stand below each other. Its height is a share of the office page, which is shorter than the
 * screen while a notice stands above it.
 */
export const DOCK_SCROLL_CLASS =
  "flex flex-col gap-4 overflow-y-auto overscroll-contain p-4 phone:h-full beside:max-h-[min(80cqh,calc(100cqh-13.25rem-var(--setup-room,0rem)))]";

/** On a phone the form and its chat scroll as one, since the card has no room for two that scroll. */
export const DOCK_FORM_HEIGHT_CLASS =
  "phone:h-full phone:overflow-y-auto phone:overscroll-contain beside:h-[min(80cqh,calc(100cqh-13.25rem-var(--setup-room,0rem)),46rem)]";
