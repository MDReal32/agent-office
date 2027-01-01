import { once } from "node:events";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

import { HOME_REPOSITORIES, POLL_MS } from "./support/const.js";
import { prepareOfficeHome } from "./support/prepare-office-home.js";
import { startOffice } from "./support/start-office.js";

const MAIN_MARK = "--main";

/**
 * Keeps an office home under test open for a person to use, on `PORT` or the next free port after it. It is what the
 * tests start, so what is seen in a browser is what they check. Every word after the script's name is a repository of
 * the home, and `--main <name>` names the one the home was made from. It stops on Ctrl+C, or once a file named `stop`
 * is in its folder, for whoever can't signal it.
 */
const words = process.argv.slice(2);
const mark = words.indexOf(MAIN_MARK);
const main = mark === -1 ? undefined : words[mark + 1];
const named = words.filter((_, index) => mark === -1 || (index !== mark && index !== mark + 1));
const repositories = named.length > 0 || main ? named : HOME_REPOSITORIES;
const office = await startOffice({ place: prepareOfficeHome({ repositories, main }) });
const stopFile = join(office.place.folder, "stop");
const session = JSON.stringify({ accessToken: office.accessToken, superadmin: true });
process.stdout.write(`
The office home is open at ${office.url}, in ${office.place.workspace}.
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
