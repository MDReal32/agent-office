import { once } from "node:events";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

import { POLL_MS } from "./support/const.js";
import { prepareOfficeFolder } from "./support/prepare-office-folder.js";
import { startOffice } from "./support/start-office.js";

/**
 * Keeps an office under test open for a person to use, on `PORT` or the next free port after it. It is what the tests
 * start, so what is seen in a browser is what they check. Every word after the script's name is a project the office
 * works on by itself. It stops on Ctrl+C, or once a file named `stop` is in its folder, for whoever can't signal it.
 */
const projects = Object.fromEntries(process.argv.slice(2).map(name => [name, "."]));
const office = await startOffice({ place: prepareOfficeFolder({ projects }) });
const stopFile = join(office.place.folder, "stop");
const session = JSON.stringify({ accessToken: office.accessToken, superadmin: true });
process.stdout.write(`
The office is open at ${office.url}, in ${office.place.folder}.
To sign in as its owner, open it, run this in the page and reload it:
  localStorage.setItem("agent-office.session", ${JSON.stringify(session)})
For its API, send this header:
  Authorization: Bearer ${office.accessToken}
To stop it, press Ctrl+C or create ${stopFile}.
`);

const waitForStopFile = async () => {
  while (!existsSync(stopFile)) {
    await wait(POLL_MS);
  }
};

await Promise.race([once(process, "SIGINT"), once(process, "SIGTERM"), waitForStopFile()]);
await office.stop();
process.exit(0);
