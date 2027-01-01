import type { RepositoryDisconnection } from "@agent-office/api";

import { CALL_OFF_NOTE, DISCONNECTING_NOTE, DISCONNECTION_WARNINGS, PUT_BACK_NOTE } from "./const";
import { DisconnectionFacts } from "./DisconnectionFacts";
import { describeWaiting } from "./describe-waiting";

interface DisconnectionDetailsProps {
  disconnection: RepositoryDisconnection;
}

/**
 * What the owner has to know in the request's state. The counts are shown only while they decide: later
 * they are either counted down in words or out of date.
 */
export const DisconnectionDetails = ({ disconnection }: DisconnectionDetailsProps) => {
  switch (disconnection.state) {
    case "asked":
      return (
        <>
          <DisconnectionFacts disconnection={disconnection} />
          <ul className="wrap-anywhere flex flex-col gap-1 text-amber-300 text-sm">
            {DISCONNECTION_WARNINGS.map(warning => (
              <li key={warning}>{warning}</li>
            ))}
          </ul>
        </>
      );
    case "stopping":
      return (
        <div className="wrap-anywhere flex flex-col gap-1 text-sm">
          <p role="status">{describeWaiting(disconnection.runningAgents)}</p>
          <p className="text-neutral-400">{CALL_OFF_NOTE}</p>
        </div>
      );
    case "disconnecting":
      return (
        <p role="status" className="wrap-anywhere text-sm">
          {DISCONNECTING_NOTE}
        </p>
      );
    case "failed":
      return (
        <div className="wrap-anywhere flex flex-col gap-1 text-sm">
          <p role="alert" className="text-red-400">
            {disconnection.problem}
          </p>
          <p className="text-neutral-400">{PUT_BACK_NOTE}</p>
        </div>
      );
  }
};
