export const formatPushDate = (pushedAt: string) =>
  new Date(pushedAt).toLocaleDateString(undefined, { day: "numeric", month: "long", year: "numeric" });
