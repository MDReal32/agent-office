import { z } from "zod";

export const officePackageSchema = z.looseObject({
  name: z.string().min(1),
  version: z.string().min(1)
});
