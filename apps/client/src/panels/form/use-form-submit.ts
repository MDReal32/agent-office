import { type FormEvent, useState } from "react";

import { describeError } from "../../connection/describe-error";

/**
 * Runs a form's save once at a time, and keeps the office's reason when it refuses.
 */
export const useFormSubmit = (save: () => Promise<void>) => {
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setSaving(true);
    setError(null);
    try {
      await save();
    } catch (failure) {
      setError(describeError(failure));
    } finally {
      setSaving(false);
    }
  };

  return { saving, error, submit };
};
