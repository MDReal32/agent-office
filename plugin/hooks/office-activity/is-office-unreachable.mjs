/**
 * True when the office is not running or did not answer in time, which is normal whenever no one has
 * the office open, unlike any other failure.
 */
export const isOfficeUnreachable = error =>
  error?.name === "TimeoutError" ||
  error?.name === "AbortError" ||
  (error instanceof TypeError && error.cause?.code === "ECONNREFUSED");
