import { FLOATING_CARD_CLASS } from "../panels/const";
import { PRIMARY_BUTTON_CLASS } from "../panels/form/const";

interface SignInNoticeProps {
  reason: string;
  onLeave: () => void;
}

/**
 * Shown over the office when the sign-in ended while something typed wasn't saved, so it can be copied
 * before signing in again, which loads the page anew.
 */
export const SignInNotice = ({ reason, onLeave }: SignInNoticeProps) => (
  <div className="pointer-events-none fixed inset-x-4 bottom-24 z-30 flex justify-center">
    <div role="alert" className={`${FLOATING_CARD_CLASS} flex items-center gap-3 rounded-xl p-3 text-sm`}>
      <p className="text-neutral-100">{reason} What you typed isn't saved, so copy it first.</p>
      <button type="button" onClick={onLeave} className={`${PRIMARY_BUTTON_CLASS} shrink-0`}>
        Sign in again
      </button>
    </div>
  </div>
);
