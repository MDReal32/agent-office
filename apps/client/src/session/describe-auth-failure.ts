/**
 * `unauthorized` is passed in because a 401 means something different at each step of a GitHub
 * sign-in: one that could not start, or a state or code the office can no longer use.
 */
export const describeAuthFailure = (status: number, unauthorized: string) => {
  if (status === 401) {
    return unauthorized;
  }
  if (status === 403) {
    return "Your GitHub account is not a member of the GitHub organization the office lets in.";
  }
  if (status === 502) {
    return "GitHub did not answer. Try again in a moment.";
  }
  if (status === 503) {
    return "GitHub sign-in is not set up on the server.";
  }
  return `The office answered ${status} to the sign-in.`;
};
