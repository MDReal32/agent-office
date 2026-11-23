import type { AdminSession } from "./admin-session";
import type { SignInCredentials } from "./sign-in-credentials";

export interface SignInRequest {
  route: "token";
  body: SignInCredentials;
}

export interface RefreshRequest {
  route: "refresh-token";
  body: Pick<AdminSession, "refreshToken">;
}

export type AdminAuthRequest = SignInRequest | RefreshRequest;
