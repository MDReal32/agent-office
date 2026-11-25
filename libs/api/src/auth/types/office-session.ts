/**
 * What every sign-in answers. The office keeps sessions in memory, so a restart of the office
 * service ends them all.
 */
export interface OfficeSession {
  accessToken: string;
  expiresIn: number;
}
