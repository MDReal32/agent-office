import { START_REFUSALS } from "../const";

export const isStartRefusal = (error: unknown): error is Error =>
  START_REFUSALS.some(refusal => error instanceof refusal);
