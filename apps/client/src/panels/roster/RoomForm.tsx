import { ROSTER_ID_MAX_LENGTH, ROSTER_ID_PATTERN, type RosterRoom } from "@agent-office/api";
import { useState } from "react";

import { confirmDiscard } from "../form/confirm-discard";
import { FIELD_CLASS, LABEL_CLASS } from "../form/const";
import { FormActions } from "../form/FormActions";
import { useFormSubmit } from "../form/use-form-submit";
import { useUnsavedWarning } from "../form/use-unsaved-warning";
import { ROSTER_ID_FORMAT } from "./const";
import { splitList } from "./split-list";

interface RoomFormProps {
  room: RosterRoom | null;
  onSave: (room: RosterRoom) => Promise<void>;
  onCancel: () => void;
}

export const RoomForm = ({ room, onSave, onCancel }: RoomFormProps) => {
  const openedDepartments = room?.departments.join(", ") ?? "";
  const [id, setId] = useState(room?.id ?? "");
  const [departments, setDepartments] = useState(openedDepartments);
  const { saving, error, submit } = useFormSubmit(() => onSave({ id, departments: splitList(departments) }));
  const unsaved = id !== (room?.id ?? "") || departments !== openedDepartments;
  useUnsavedWarning(unsaved);

  const cancel = () => {
    if (confirmDiscard(unsaved)) {
      onCancel();
    }
  };

  return (
    <form onSubmit={submit} className="flex flex-col gap-3">
      <h3 className="text-sm font-medium text-neutral-100">{room ? `Edit ${room.id}` : "New room"}</h3>
      <label className={LABEL_CLASS}>
        Room id
        <input
          value={id}
          onChange={event => setId(event.target.value)}
          required
          pattern={ROSTER_ID_PATTERN.source}
          title={ROSTER_ID_FORMAT}
          maxLength={ROSTER_ID_MAX_LENGTH}
          placeholder="engineering"
          className={FIELD_CLASS}
        />
      </label>
      <label className={LABEL_CLASS}>
        Departments, in seating order, separated by commas
        <input
          value={departments}
          onChange={event => setDepartments(event.target.value)}
          placeholder="frontend, backend, qa"
          className={FIELD_CLASS}
        />
      </label>
      <FormActions saving={saving} error={error} onCancel={cancel} />
    </form>
  );
};
