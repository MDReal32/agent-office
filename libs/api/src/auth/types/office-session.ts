/**
 * What every sign-in answers. The office keeps sessions in memory, so a restart of the office
 * service ends them all. `superadmin` is true for the person who signed in to the office first.
 */
export interface OfficeSession {
  accessToken: string;
  expiresIn: number;
  superadmin: boolean;
}
