/**
 * What every sign-in answers. The office keeps sessions in its database, so a restart of the
 * office service ends none. `superadmin` is true for the person who signed in to the office first.
 */
export interface OfficeSession {
  accessToken: string;
  expiresIn: number;
  superadmin: boolean;
}
