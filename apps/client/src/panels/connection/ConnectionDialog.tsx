import type { RepositoryConnection } from "@agent-office/api";
import { useEffect, useRef, useState } from "react";

import { ConnectionFacts } from "./ConnectionFacts";
import { ACCEPT_LABEL, CONNECTION_TITLE, DECLINE_LABEL, DIALOG_BUTTON_CLASS } from "./const";

interface ConnectionDialogProps {
  connection: RepositoryConnection;
  error: string | null;
  onAccept: (id: string) => Promise<void>;
  onTurnDown: (id: string) => Promise<void>;
}

/**
 * Asks whether the repository the coordinator found is the right one. Until the yes nothing is changed,
 * and leaving it any other way is a no. While it is being connected a no calls that off, and the window
 * stays until everything is as it was.
 */
export const ConnectionDialog = ({ connection, error, onAccept, onTurnDown }: ConnectionDialogProps) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const [sending, setSending] = useState(false);
  const connecting = connection.state === "connecting";

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  const answer = async (send: (id: string) => Promise<void>) => {
    if (sending) {
      return;
    }
    setSending(true);
    await send(connection.id);
    setSending(false);
  };

  return (
    <dialog
      ref={dialog}
      aria-labelledby="connection-title"
      onCancel={event => {
        event.preventDefault();
        void answer(onTurnDown);
      }}
      className="m-auto w-[calc(100vw-2rem)] max-w-md rounded-2xl border border-white/10 bg-neutral-900 p-5 text-neutral-100 shadow-2xl backdrop:bg-black/60"
    >
      <div className="flex flex-col gap-4">
        <h2 id="connection-title" className="font-semibold text-lg">
          {CONNECTION_TITLE[connection.state]}
        </h2>
        <div className="wrap-anywhere flex flex-col gap-1">
          <a
            href={connection.address}
            target="_blank"
            rel="noreferrer"
            className="font-medium text-sky-300 underline hover:text-sky-200"
          >
            {connection.github}
          </a>
          {connection.description && <p className="text-neutral-300 text-sm">{connection.description}</p>}
        </div>
        <ConnectionFacts connection={connection} />
        {connection.state === "failed" && (
          <p role="alert" className="wrap-anywhere text-red-400 text-sm">
            {connection.problem}
          </p>
        )}
        {error && (
          <p role="alert" className="wrap-anywhere text-red-400 text-sm">
            {error}
          </p>
        )}
        <div className="flex gap-2">
          <button
            type="button"
            disabled={sending}
            onClick={() => void answer(onTurnDown)}
            className={`${DIALOG_BUTTON_CLASS} bg-white/10 text-neutral-200 hover:bg-white/15`}
          >
            {DECLINE_LABEL[connection.state]}
          </button>
          <button
            type="button"
            disabled={sending || connecting}
            onClick={() => void answer(onAccept)}
            className={`${DIALOG_BUTTON_CLASS} bg-sky-600 text-white hover:bg-sky-500`}
          >
            {ACCEPT_LABEL[connection.state]}
          </button>
        </div>
      </div>
    </dialog>
  );
};
