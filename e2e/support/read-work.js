import assert from "node:assert/strict";

import { OFFICE_API } from "./const.js";

/** What the office's page shows of the work: the projects, the features, the tasks and the plan's use. */
export const readWork = async ({ url, accessToken }) => {
  const response = await fetch(`${url}${OFFICE_API}/work`, { headers: { Authorization: `Bearer ${accessToken}` } });
  assert.equal(response.status, 200, "the office didn't show its work");

  return response.json();
};
