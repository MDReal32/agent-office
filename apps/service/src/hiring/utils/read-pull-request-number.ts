import { HireFailedException } from "../exceptions/hire-failed.exception";

const PULL_REQUEST_NUMBER = /\/pull\/(\d+)$/;

export const readPullRequestNumber = (url: string) => {
  const number = PULL_REQUEST_NUMBER.exec(url)?.[1];
  if (!number) {
    throw new HireFailedException(`gh answered ${url} instead of a pull request's link`);
  }

  return Number(number);
};
