import { GENDER, type Gender, type Person } from "@agent-office/api";

/**
 * A woman is drawn without a beard, so switching to female takes it away.
 */
export const withGender = (person: Person, gender: Gender) => ({
  ...person,
  gender,
  look: { ...person.look, beard: gender === GENDER.female ? false : person.look.beard }
});
