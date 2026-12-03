import { timingSafeEqual } from "node:crypto";

import type { PasswordSignIn } from "@agent-office/api";

import { env } from "../../env";
import { hashSecret } from "./hash-secret";

/**
 * The root account is read from `OFFICE_ROOT_EMAIL` and `OFFICE_ROOT_PASSWORD`. The passwords are
 * compared as hashes of equal length, in constant time.
 */
export const matchesRootCredentials = ({ email, password }: PasswordSignIn) => {
  if (!env.OFFICE_ROOT_EMAIL || !env.OFFICE_ROOT_PASSWORD) {
    return false;
  }

  const isRootEmail = email.toLowerCase() === env.OFFICE_ROOT_EMAIL.toLowerCase();
  const isRootPassword = timingSafeEqual(
    Buffer.from(hashSecret(password)),
    Buffer.from(hashSecret(env.OFFICE_ROOT_PASSWORD))
  );
  return isRootEmail && isRootPassword;
};
