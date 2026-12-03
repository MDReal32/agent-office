import { ROLE_SIGNATURE } from "./const";

/**
 * Department agents open their messages with their role so that nothing they post outside the office
 * reads as a founder's. The office already names the author of every message, so the page drops it.
 */
export const stripRoleSignature = (text: string) => text.replace(ROLE_SIGNATURE, "");
