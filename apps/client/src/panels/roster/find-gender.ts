import { GENDER } from "@agent-office/api";

export const findGender = (value: string) => Object.values(GENDER).find(gender => gender === value);
