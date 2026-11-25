const TIME = { hour: "2-digit", minute: "2-digit", hourCycle: "h23" } satisfies Intl.DateTimeFormatOptions;

/**
 * When a limit's window starts again, in the founder's own time: the time alone when it is today,
 * with the weekday in front when it is a later day.
 */
export const formatResetTime = (resetsAt: string, now: Date) => {
  const reset = new Date(resetsAt);
  const time = reset.toLocaleTimeString(undefined, TIME);

  return reset.toDateString() === now.toDateString()
    ? time
    : `${reset.toLocaleDateString(undefined, { weekday: "short" })} ${time}`;
};
