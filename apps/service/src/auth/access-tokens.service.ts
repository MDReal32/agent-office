import type { OfficeSession } from "@agent-office/api";
import { Injectable } from "@nestjs/common";

import { ACCESS_TOKEN_BYTES, ACCESS_TOKEN_TTL_MS } from "./const";
import type { IssuedAccessToken } from "./types/issued-access-token";
import { generateSecret } from "./utils/generate-secret";
import { hashSecret } from "./utils/hash-secret";

/**
 * The office keeps no accounts and no database, so its access tokens live in memory: restarting
 * the office service signs everyone out. Only each token's hash is kept, with the desk of the
 * founder it was issued to.
 */
@Injectable()
export class AccessTokensService {
  private readonly issuedByTokenHash = new Map<string, IssuedAccessToken>();

  issue(founderDeskId: string, superadmin: boolean) {
    this.forgetExpired();
    const accessToken = generateSecret(ACCESS_TOKEN_BYTES);
    this.issuedByTokenHash.set(hashSecret(accessToken), {
      expiresAt: Date.now() + ACCESS_TOKEN_TTL_MS,
      founderDeskId
    });

    const session: OfficeSession = { accessToken, expiresIn: ACCESS_TOKEN_TTL_MS / 1000, superadmin };
    return session;
  }

  /**
   * The desk of the founder a token was issued to, or null for a token that expired or was never
   * issued.
   */
  findFounderDeskId(accessToken: string) {
    const issued = this.issuedByTokenHash.get(hashSecret(accessToken));
    return issued && issued.expiresAt > Date.now() ? issued.founderDeskId : null;
  }

  private forgetExpired() {
    const now = Date.now();
    for (const [tokenHash, { expiresAt }] of this.issuedByTokenHash) {
      if (expiresAt <= now) {
        this.issuedByTokenHash.delete(tokenHash);
      }
    }
  }
}
