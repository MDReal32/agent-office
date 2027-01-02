/** The route for one repository's brief, or for the first one's while none is picked. */
export const addRepository = (route: string, repository: string | null) =>
  repository === null ? route : `${route}?${new URLSearchParams({ repository })}`;
