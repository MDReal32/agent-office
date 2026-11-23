import { BEARER_TOKEN_PATTERN } from "../const";

export const readBearerToken = (authorizationHeader: string | undefined) =>
  authorizationHeader?.match(BEARER_TOKEN_PATTERN)?.[1] ?? null;
