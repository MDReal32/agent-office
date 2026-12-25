import { PRIMARY_BUTTON_CLASS } from "../panels/form/const";

interface SignInNoticeProps {
  reason: string;
  onLeave: () => void;
}

/**
 * A bar above the office, covering none of it, when the sign-in ended while something typed wasn't
 * saved, so it can be copied before signing in again, which loads the page anew.
 */
export const SignInNotice = ({ reason, onLeave }: SignInNoticeProps) => (
  <div
    role="alert"
    className="flex shrink-0 items-center justify-center gap-3 border-white/10 border-b bg-neutral-900 px-4 py-2 text-sm"
  >
    <p className="text-neutral-100">{reason} What you typed isn't saved, so copy it first.</p>
    <button type="button" onClick={onLeave} className={`${PRIMARY_BUTTON_CLASS} shrink-0`}>
      Sign in again
    </button>
  </div>
);
