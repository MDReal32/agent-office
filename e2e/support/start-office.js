import { spawn } from "node:child_process";
import { openSync } from "node:fs";
import { join } from "node:path";

import { signOwnerIn } from "../../tools/try-office/sign-owner-in.js";
import { waitForOffice } from "../../tools/try-office/wait-for-office.js";
import { OFFICE_EXECUTABLE } from "./const.js";
import { findFreePort } from "./find-free-port.js";
import { prepareOfficeFolder } from "./prepare-office-folder.js";
import { stopOffice } from "./stop-office.js";

/**
 * Starts the built office in a folder of its own and signs its owner in. Given the `place` of an office that was
 * stopped, it starts that one again, with all it kept. What the office logs goes to `office.log` in the folder.
 */
export const startOffice = async ({ place = prepareOfficeFolder(), port, environment = {} } = {}) => {
  const url = `http://localhost:${port ?? (await findFreePort())}`;
  const log = openSync(join(place.folder, "office.log"), "a");
  const office = spawn(OFFICE_EXECUTABLE, ["--no-open"], {
    cwd: place.workspace,
    stdio: ["ignore", log, log],
    env: {
      PATH: process.env.PATH,
      HOME: place.home,
      AGENT_OFFICE_URL: url,
      AGENT_OFFICE_GITHUB_CLIENT_ID: "try-office",
      AGENT_OFFICE_GITHUB_CLIENT_SECRET: "try-office",
      ...environment
    }
  });
  try {
    await waitForOffice(url);
  } catch (error) {
    await stopOffice(office);
    throw error;
  }

  return {
    url,
    place,
    accessToken: signOwnerIn(place.databaseFile),
    stop: () => stopOffice(office)
  };
};
