import { BUTTON_CLASS, PRIMARY_BUTTON_CLASS } from "./const";

interface FormActionsProps {
  saving: boolean;
  error: string | null;
  onCancel: () => void;
  submitLabel?: string;
  savingLabel?: string;
}

export const FormActions = ({
  saving,
  error,
  onCancel,
  submitLabel = "Save",
  savingLabel = "Saving…"
}: FormActionsProps) => (
  <div className="flex flex-col gap-2">
    {error && <p className="wrap-anywhere text-red-400 text-xs">{error}</p>}
    <div className="flex justify-end gap-2">
      <button type="button" onClick={onCancel} className={BUTTON_CLASS}>
        Cancel
      </button>
      <button type="submit" disabled={saving} className={PRIMARY_BUTTON_CLASS}>
        {saving ? savingLabel : submitLabel}
      </button>
    </div>
  </div>
);
