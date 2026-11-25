import { Injectable } from "@nestjs/common";

import { GITHUB_SIGN_IN_SECRET_BYTES, GITHUB_SIGN_IN_TTL_MS } from "./const";
import type { PendingGithubSignIn } from "./types/pending-github-sign-in";
import { generateSecret } from "./utils/generate-secret";
import { hashSecret } from "./utils/hash-secret";

/**
 * Remembers each started GitHub sign-in's code verifier under its state's hash until GitHub sends
 * the browser back. A state works once and for ten minutes.
 */
@Injectable()
export class GithubSignInsService {
  private readonly pendingByStateHash = new Map<string, PendingGithubSignIn>();

  open() {
    this.forgetExpired();
    const state = generateSecret(GITHUB_SIGN_IN_SECRET_BYTES);
    const codeVerifier = generateSecret(GITHUB_SIGN_IN_SECRET_BYTES);
    this.pendingByStateHash.set(hashSecret(state), { codeVerifier, expiresAt: Date.now() + GITHUB_SIGN_IN_TTL_MS });

    return { state, codeVerifier };
  }

  consume(state: string) {
    const stateHash = hashSecret(state);
    const pending = this.pendingByStateHash.get(stateHash);
    this.pendingByStateHash.delete(stateHash);
    if (!pending || pending.expiresAt <= Date.now()) {
      return null;
    }

    return pending.codeVerifier;
  }

  private forgetExpired() {
    const now = Date.now();
    for (const [stateHash, pending] of this.pendingByStateHash) {
      if (pending.expiresAt <= now) {
        this.pendingByStateHash.delete(stateHash);
      }
    }
  }
}
