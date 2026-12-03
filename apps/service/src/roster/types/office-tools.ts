import type { OfficeToolsService } from "../office-tools.service";

/**
 * What a session needs of the office's tools, so a test can give it a server without the roster.
 */
export type OfficeTools = Pick<OfficeToolsService, "createServer">;
