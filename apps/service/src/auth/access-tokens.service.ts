import type { OfficeSession } from "@example-org/office-api";
import { Injectable } from "@nestjs/common";

import { ACCESS_TOKEN_BYTES, ACCESS_TOKEN_TTL_MS } from "./const";
import { generateSecret } from "./utils/generate-secret";
import { hashSecret } from "./utils/hash-secret";

/**
 * The office keeps no accounts and no database, so its access tokens live in memory: restarting
 * the office service signs everyone out. Only each token's hash is kept.
 */
@Injectable()
export class AccessTokensService {
  private readonly expiryByTokenHash = new Map<string, number>();

  issue() {
    this.forgetExpired();
    const accessToken = generateSecret(ACCESS_TOKEN_BYTES);
    this.expiryByTokenHash.set(hashSecret(accessToken), Date.now() + ACCESS_TOKEN_TTL_MS);

    const session: OfficeSession = { accessToken, expiresIn: ACCESS_TOKEN_TTL_MS / 1000 };
    return session;
  }

  isValid(accessToken: string) {
    const expiresAt = this.expiryByTokenHash.get(hashSecret(accessToken));
    return expiresAt !== undefined && expiresAt > Date.now();
  }

  private forgetExpired() {
    const now = Date.now();
    for (const [tokenHash, expiresAt] of this.expiryByTokenHash) {
      if (expiresAt <= now) {
        this.expiryByTokenHash.delete(tokenHash);
      }
    }
  }
}
