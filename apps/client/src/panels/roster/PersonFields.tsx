import { GENDER, HAIR_STYLE, type Person } from "@agent-office/api";

import { FIELD_CLASS, LABEL_CLASS } from "../form/const";
import { LOOK_COLORS } from "./const";
import { findGender } from "./find-gender";
import { findHairStyle } from "./find-hair-style";
import { withGender } from "./with-gender";

interface PersonFieldsProps {
  person: Person;
  onChange: (person: Person) => void;
}

export const PersonFields = ({ person, onChange }: PersonFieldsProps) => {
  const setLook = (look: Partial<Person["look"]>) => onChange({ ...person, look: { ...person.look, ...look } });

  return (
    <div className="flex flex-col gap-2 rounded-lg bg-white/5 p-2">
      <div className="grid grid-cols-2 gap-2">
        <label className={LABEL_CLASS}>
          Name
          <input
            value={person.name}
            onChange={event => onChange({ ...person, name: event.target.value })}
            required
            className={FIELD_CLASS}
          />
        </label>
        <label className={LABEL_CLASS}>
          Gender
          <select
            value={person.gender}
            onChange={event => onChange(withGender(person, findGender(event.target.value) ?? person.gender))}
            className={FIELD_CLASS}
          >
            {Object.values(GENDER).map(gender => (
              <option key={gender} value={gender}>
                {gender}
              </option>
            ))}
          </select>
        </label>
        <label className={LABEL_CLASS}>
          Hair
          <select
            value={person.look.hair}
            onChange={event => setLook({ hair: findHairStyle(event.target.value) ?? person.look.hair })}
            className={FIELD_CLASS}
          >
            {Object.values(HAIR_STYLE).map(hair => (
              <option key={hair} value={hair}>
                {hair}
              </option>
            ))}
          </select>
        </label>
        <div className="flex items-end gap-3 pb-1 text-xs text-neutral-300">
          <label className="flex items-center gap-1">
            <input
              type="checkbox"
              checked={person.look.glasses}
              onChange={event => setLook({ glasses: event.target.checked })}
            />
            Glasses
          </label>
          {person.gender === GENDER.male && (
            <label className="flex items-center gap-1">
              <input
                type="checkbox"
                checked={person.look.beard}
                onChange={event => setLook({ beard: event.target.checked })}
              />
              Beard
            </label>
          )}
        </div>
      </div>
      <div className="flex gap-3">
        {LOOK_COLORS.map(([key, label]) => (
          <label key={key} className="flex flex-col items-center gap-1 text-xs text-neutral-400">
            <input
              type="color"
              value={person.look[key]}
              onChange={event => setLook({ [key]: event.target.value })}
              className="h-7 w-10 cursor-pointer rounded border border-white/10 bg-transparent"
            />
            {label}
          </label>
        ))}
      </div>
    </div>
  );
};
