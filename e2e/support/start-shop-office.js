import { prepareOfficeFolder } from "./prepare-office-folder.js";
import { startOffice } from "./start-office.js";

/**
 * Starts an office that works on one project by itself, `shop`, so that it reads what its owner writes in the chat. It
 * has no Discord, and its Claude Code is the stand-in. Given the `place` of such an office that was stopped, it starts
 * that one again.
 */
export const startShopOffice = (place = prepareOfficeFolder({ projects: { shop: "." } })) => startOffice({ place });
