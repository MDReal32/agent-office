import type { Request } from "express";

export interface FounderRequest extends Request {
  founderDeskId?: string;
}
