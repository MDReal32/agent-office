/**
 * `founderDeskId` is the desk of the founder the token was issued to, such as `founder-root`.
 */
export interface IssuedAccessToken {
  expiresAt: number;
  founderDeskId: string;
}
