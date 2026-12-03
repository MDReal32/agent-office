export class GithubCheckFailedError extends Error {
  constructor(host: string, reason: string, options?: ErrorOptions) {
    super(`Could not check the GitHub App with ${host}: ${reason}. Nothing was saved.`, options);
    this.name = "GithubCheckFailedError";
  }
}
