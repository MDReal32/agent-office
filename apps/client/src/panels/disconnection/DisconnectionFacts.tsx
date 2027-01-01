import type { RepositoryDisconnection } from "@agent-office/api";

import { DetailRow } from "../desk/DetailRow";

interface DisconnectionFactsProps {
  disconnection: RepositoryDisconnection;
}

export const DisconnectionFacts = ({ disconnection }: DisconnectionFactsProps) => (
  <dl className="wrap-anywhere grid grid-cols-2 gap-3 [&>*:last-child]:col-span-full">
    <DetailRow label="Unfinished features">{disconnection.unfinishedFeatures}</DetailRow>
    <DetailRow label="Agents at work">{disconnection.runningAgents}</DetailRow>
    <DetailRow label="Its folder is kept in">{disconnection.folder}</DetailRow>
  </dl>
);
