import type { SDKControlGetUsageResponse } from "@anthropic-ai/claude-agent-sdk";

export type UsageWindow = NonNullable<NonNullable<SDKControlGetUsageResponse["rate_limits"]>["five_hour"]>;
