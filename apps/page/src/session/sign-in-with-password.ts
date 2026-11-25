import { OFFICE_AUTH_ROUTE, type OfficeSession, type PasswordSignIn } from "@example-org/office-api";

import { describeAuthFailure } from "./describe-auth-failure";
import { postOfficeAuth } from "./post-office-auth";
import type { StoredSession } from "./types/stored-session";

export const signInWithPassword = async (credentials: PasswordSignIn) => {
  const response = await postOfficeAuth(OFFICE_AUTH_ROUTE.token, credentials);
  if (!response.ok) {
    throw new Error(describeAuthFailure(response.status, "The email or password is incorrect."));
  }

  const { accessToken }: OfficeSession = await response.json();
  const session: StoredSession = { accessToken };
  return session;
};
