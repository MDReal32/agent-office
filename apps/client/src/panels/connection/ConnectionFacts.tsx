import type { RepositoryConnection } from "@agent-office/api";

import { DetailRow } from "../desk/DetailRow";
import { formatPushDate } from "./format-push-date";

interface ConnectionFactsProps {
  connection: RepositoryConnection;
}

export const ConnectionFacts = ({ connection }: ConnectionFactsProps) => (
  <dl className="wrap-anywhere grid grid-cols-2 gap-3">
    <DetailRow label="Visible to">{connection.isPrivate ? "Only invited people" : "Everyone"}</DetailRow>
    <DetailRow label="Branch">{connection.branch}</DetailRow>
    <DetailRow label="Name in the office">{connection.name}</DetailRow>
    {connection.pushedAt && <DetailRow label="Last push">{formatPushDate(connection.pushedAt)}</DetailRow>}
  </dl>
);
