import type { RepositoryDisconnection } from "@agent-office/api";
import { useEffect, useRef, useState } from "react";

import { DIALOG_BUTTON_CLASS } from "../connection/const";
import { ACCEPT_LABEL, DECLINE_LABEL, DISCONNECTION_TITLE } from "./const";
import { DisconnectionDetails } from "./DisconnectionDetails";

interface DisconnectionDialogProps {
  disconnection: RepositoryDisconnection;
  readFor: object | null;
  newestChange: object | null;
  error: string | null;
  onAccept: (id: string) => Promise<boolean>;
  onTurnDown: (id: string) => Promise<boolean>;
}

/**
 * Asks before a repository leaves the office, and then shows how far that is. Leaving it any other way
 * than with a yes is the no of its state, and no way at all while the repository is taken out, which
 * nothing can stop. The window goes only with the request: a browser that closes it anyway, as on a second
 * Escape, gets it opened again. It sends one answer at a time, and one the office took holds it until a
 * reading comes for another change than `readFor` or `newestChange` at the moment it was sent, since a
 * reading for either can still show the request as it was answered. One the office refused frees it at once.
 */
export const DisconnectionDialog = ({
  disconnection,
  readFor,
  newestChange,
  error,
  onAccept,
  onTurnDown
}: DisconnectionDialogProps) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const inFlight = useRef(false);
  const [sending, setSending] = useState(false);
  const [answeredFor, setAnsweredFor] = useState<readonly (object | null)[]>([]);
  const locked = sending || answeredFor.includes(readFor);
  const acceptLabel = ACCEPT_LABEL[disconnection.state];
  const declineLabel = DECLINE_LABEL[disconnection.state];

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  const answer = async (send: (id: string) => Promise<boolean>) => {
    if (inFlight.current || locked) {
      return;
    }
    inFlight.current = true;
    setSending(true);
    const changes = [readFor, newestChange];
    const taken = await send(disconnection.id);
    inFlight.current = false;
    setAnsweredFor(taken ? changes : []);
    setSending(false);
  };

  const leave = () => {
    if (declineLabel) {
      void answer(onTurnDown);
    }
  };

  return (
    <dialog
      ref={dialog}
      aria-labelledby="disconnection-title"
      onCancel={event => {
        event.preventDefault();
        leave();
      }}
      onClose={() => {
        dialog.current?.showModal();
        leave();
      }}
      className="m-auto w-[calc(100vw-2rem)] max-w-md rounded-2xl border border-white/10 bg-neutral-900 p-5 text-neutral-100 shadow-2xl backdrop:bg-black/60"
    >
      <div className="flex flex-col gap-4">
        <h2 id="disconnection-title" className="font-semibold text-lg">
          {DISCONNECTION_TITLE[disconnection.state]}
        </h2>
        <div className="wrap-anywhere flex flex-col gap-1">
          <p className="font-medium">{disconnection.name}</p>
          <a
            href={disconnection.address}
            target="_blank"
            rel="noreferrer"
            className="text-sky-300 text-sm underline hover:text-sky-200"
          >
            {disconnection.github}
          </a>
        </div>
        <DisconnectionDetails disconnection={disconnection} />
        {error && (
          <p role="alert" className="wrap-anywhere text-red-400 text-sm">
            {error}
          </p>
        )}
        {(acceptLabel || declineLabel) && (
          <div className="flex flex-wrap gap-2">
            {declineLabel && (
              <button
                type="button"
                disabled={locked}
                onClick={() => void answer(onTurnDown)}
                className={`${DIALOG_BUTTON_CLASS} whitespace-nowrap bg-white/10 text-neutral-200 hover:bg-white/15`}
              >
                {declineLabel}
              </button>
            )}
            {acceptLabel && (
              <button
                type="button"
                disabled={locked}
                onClick={() => void answer(onAccept)}
                className={`${DIALOG_BUTTON_CLASS} whitespace-nowrap bg-red-600 text-white hover:bg-red-500`}
              >
                {acceptLabel}
              </button>
            )}
          </div>
        )}
      </div>
    </dialog>
  );
};
