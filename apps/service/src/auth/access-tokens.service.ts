import type { DatabaseSync } from "node:sqlite";

import type { OfficeSession } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";

import { DATABASE } from "../database/const";
import { ACCESS_TOKEN_BYTES, ACCESS_TOKEN_TTL_MS } from "./const";
import { accessTokenRowSchema } from "./schema/access-token-row.schema";
import { generateSecret } from "./utils/generate-secret";
import { hashSecret } from "./utils/hash-secret";

/**
 * The office's access tokens are kept in its database, so restarting the office signs nobody out.
 * Only each token's hash is kept, with the desk of the founder it was issued to and when it expires.
 */
@Injectable()
export class AccessTokensService {
  constructor(@Inject(DATABASE) private readonly database: DatabaseSync) {}

  issue(founderDeskId: string, superadmin: boolean) {
    this.forgetExpired();
    const accessToken = generateSecret(ACCESS_TOKEN_BYTES);
    this.database
      .prepare("INSERT INTO access_tokens (token_hash, founder_desk_id, expires_at) VALUES (?, ?, ?)")
      .run(hashSecret(accessToken), founderDeskId, Date.now() + ACCESS_TOKEN_TTL_MS);

    const session: OfficeSession = { accessToken, expiresIn: ACCESS_TOKEN_TTL_MS / 1000, superadmin };
    return session;
  }

  /**
   * The desk of the founder a token was issued to, or null for a token that expired or was never
   * issued.
   */
  findFounderDeskId(accessToken: string) {
    const row = this.database
      .prepare("SELECT founder_desk_id FROM access_tokens WHERE token_hash = ? AND expires_at > ?")
      .get(hashSecret(accessToken), Date.now());

    return row ? accessTokenRowSchema.parse(row).founder_desk_id : null;
  }

  private forgetExpired() {
    this.database.prepare("DELETE FROM access_tokens WHERE expires_at <= ?").run(Date.now());
  }
}
