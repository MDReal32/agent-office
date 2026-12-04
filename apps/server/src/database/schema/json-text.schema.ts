import { z } from "zod";

/**
 * A text column holding JSON, read into what `schema` describes.
 */
export const jsonTextSchema = <Schema extends z.ZodType>(schema: Schema) =>
  z
    .string()
    .transform((text, context) => {
      try {
        return JSON.parse(text);
      } catch (error) {
        context.addIssue({ code: "custom", message: `not JSON: ${error}` });
        return z.NEVER;
      }
    })
    .pipe(schema);
