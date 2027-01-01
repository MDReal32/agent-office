import type { RepositoryDisconnection } from "@agent-office/api";

import { DISCONNECTING_NOTE, DISCONNECTION_WARNINGS } from "./const";
import { DisconnectionFacts } from "./DisconnectionFacts";
import { describeWaiting } from "./describe-waiting";

interface DisconnectionDetailsProps {
  disconnection: RepositoryDisconnection;
}

/**
 * What the owner has to know in the request's state. The counts are shown only while they decide: later
 * they are either counted down in words or out of date. After the yes it says nothing of its own about
 * what was changed or put back: a failure can leave the home half changed, which only the office knows,
 * so its problem is shown as it is.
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
        <p role="status" className="wrap-anywhere text-sm">
          {describeWaiting(disconnection.runningAgents)}
        </p>
      );
    case "disconnecting":
      return (
        <p role="status" className="wrap-anywhere text-sm">
          {DISCONNECTING_NOTE}
        </p>
      );
    case "failed":
      return (
        <p role="alert" className="wrap-anywhere text-red-400 text-sm">
          {disconnection.problem}
        </p>
      );
  }
};
