import { BRIEF_MAX_LENGTH, type BriefEdit } from "@agent-office/api";
import { useState } from "react";

import { confirmDiscard } from "../form/confirm-discard";
import { FIELD_CLASS, LABEL_CLASS } from "../form/const";
import { FormActions } from "../form/FormActions";
import { useFormSubmit } from "../form/use-form-submit";
import { useUnsavedWarning } from "../form/use-unsaved-warning";

interface BriefTextFormProps {
  opened: string | null;
  onSave: (edit: BriefEdit) => Promise<void>;
  onClose: () => void;
}

export const BriefTextForm = ({ opened, onSave, onClose }: BriefTextFormProps) => {
  const [replaces] = useState(opened);
  const [text, setText] = useState(opened ?? "");
  const unsaved = text !== (replaces ?? "");
  const { saving, error, submit } = useFormSubmit(async () => {
    await onSave({ text, replaces });
    onClose();
  });
  useUnsavedWarning(unsaved);

  const cancel = () => {
    if (confirmDiscard(unsaved)) {
      onClose();
    }
  };

  return (
    <form onSubmit={submit} className="flex flex-col gap-3">
      <label className={LABEL_CLASS}>
        The brief, in Markdown
        <textarea
          value={text}
          onChange={event => setText(event.target.value)}
          required
          rows={20}
          maxLength={BRIEF_MAX_LENGTH}
          className={`${FIELD_CLASS} font-mono text-xs`}
        />
      </label>
      <FormActions saving={saving} error={error} onCancel={cancel} />
    </form>
  );
};
