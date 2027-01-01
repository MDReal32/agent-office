import { prepareOfficeHome } from "./prepare-office-home.js";
import { startOffice } from "./start-office.js";

/**
 * Starts an office home of shop and blog, each with an office of its own, so that its owner can disconnect them. It has
 * no Discord, and its Claude Code is the stand-in. Given the `place` of such a home that was stopped, it starts that one
 * again.
 */
export const startOfficeHome = (place = prepareOfficeHome()) => startOffice({ place });
