import type { WorkUsage } from "@agent-office/api";

export const formatUsage = ({ totalTokens, toolUses, durationMs }: WorkUsage) =>
  `${totalTokens.toLocaleString("en")} tokens, ${toolUses} tool uses, ${(durationMs / 1000).toFixed(1)} s`;
