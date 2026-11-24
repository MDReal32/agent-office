import type { GENDER } from "../const";

export type Gender = (typeof GENDER)[keyof typeof GENDER];
