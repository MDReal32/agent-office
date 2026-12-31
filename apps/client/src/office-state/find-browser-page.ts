import type { WorkToolEvent } from "@agent-office/api";

/** The page a tool opens in the browser, null for any other tool. */
export const findBrowserPage = ({ tool, detail }: WorkToolEvent) =>
  tool.endsWith("browser_navigate") && detail ? detail : null;
