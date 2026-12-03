import { GENDER } from "@agent-office/api";

import { personSchema } from "../../floor-plan/schema/person.schema";

export const rosterPersonSchema = personSchema.refine(
  ({ gender, look }) => gender !== GENDER.female || !look.beard,
  "a woman is drawn without a beard"
);
