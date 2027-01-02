import { setTimeout } from "node:timers/promises";

import { START_LIMIT_MS } from "./const.js";

const RETRY_MS = 200;

export const waitForOffice = async url => {
  const deadline = Date.now() + START_LIMIT_MS;
  while (Date.now() < deadline) {
    const isOpen = await fetch(url).then(
      response => response.ok,
      () => false
    );
    if (isOpen) {
      return;
    }
    await setTimeout(RETRY_MS);
  }
  throw new Error(`The office didn't open at ${url}`);
};
