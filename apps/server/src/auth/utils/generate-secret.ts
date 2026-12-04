import { randomBytes } from "node:crypto";

export const generateSecret = (bytes: number) => randomBytes(bytes).toString("base64url");
