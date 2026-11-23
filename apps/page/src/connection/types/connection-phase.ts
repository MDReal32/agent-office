/**
 * `starting` means the office is up but cannot serve the floor plan yet: PM's session has not
 * loaded, or the admin panel could not confirm the sign-in.
 */
export type ConnectionPhase = "connecting" | "starting" | "live" | "reconnecting";
