import { timingSafeEqual } from "node:crypto";

import type { PasswordSignIn } from "@example-org/office-api";

import { env } from "../../env";
import { hashSecret } from "./hash-secret";

/**
 * The root account is the one account the office shares with the admin panel, read from the same
 * `ADMIN_EMAIL` and `ADMIN_PASSWORD`. The passwords are compared as hashes of equal length, in
 * constant time.
 */
export const matchesRootCredentials = ({ email, password }: PasswordSignIn) => {
  if (!env.ADMIN_EMAIL || !env.ADMIN_PASSWORD) {
    return false;
  }

  const isRootEmail = email.toLowerCase() === env.ADMIN_EMAIL.toLowerCase();
  const isRootPassword = timingSafeEqual(
    Buffer.from(hashSecret(password)),
    Buffer.from(hashSecret(env.ADMIN_PASSWORD))
  );
  return isRootEmail && isRootPassword;
};
