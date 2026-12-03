/**
 * `founderDeskId` is the desk of the founder the token was issued to, such as `founder-octocat`.
 */
export interface IssuedAccessToken {
  expiresAt: number;
  founderDeskId: string;
}
