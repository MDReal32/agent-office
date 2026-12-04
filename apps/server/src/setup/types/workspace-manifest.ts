import type { z } from "zod";

import type { workspaceManifestSchema } from "../schema/workspace-manifest.schema";

export type WorkspaceManifest = z.output<typeof workspaceManifestSchema>;
