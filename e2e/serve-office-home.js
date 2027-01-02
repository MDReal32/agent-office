import { once } from "node:events";
import { existsSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";

import { HOME_REPOSITORIES, POLL_MS } from "./support/const.js";
import { prepareOfficeHome } from "./support/prepare-office-home.js";
import { startOffice } from "./support/start-office.js";

const MAIN_MARK = "--main";

const HOLD_MARK = "--hold";

/**
 * Keeps an office home under test open for a person to use, on `PORT` or the next free port after it. It is what the
 * tests start, so what is seen in a browser is what they check. Every word after the script's name is a repository of
 * the home, and `--main <name>` names the one the home was made from. With `--hold`, the coordinator keeps its answer to
 * “connect later” back until a file is made. It stops on Ctrl+C, or once a file named `stop` is in its folder, for
 * whoever can't signal it.
 */
const given = process.argv.slice(2);
const holdsAnswers = given.includes(HOLD_MARK);
const words = given.filter(word => word !== HOLD_MARK);
const mark = words.indexOf(MAIN_MARK);
const main = mark === -1 ? undefined : words[mark + 1];
const named = words.filter((_, index) => mark === -1 || (index !== mark && index !== mark + 1));
const repositories = named.length > 0 || main ? named : HOME_REPOSITORIES;
const office = await startOffice({ place: prepareOfficeHome({ repositories, main, holdsAnswers }) });
const { answers } = office.place;
const stopFile = join(office.place.folder, "stop");
const session = JSON.stringify({ accessToken: office.accessToken, superadmin: true });
const holding = answers
  ? `Once the owner wrote “connect later”, ${answers.heldFile} is there; create ${answers.releaseFile} for the answer.\n`
  : "";
process.stdout.write(`
The office home is open at ${office.url}, in ${office.place.workspace}.
To sign in as its owner, open it, run this in the page and reload it:
  localStorage.setItem("agent-office.session", ${JSON.stringify(session)})
For its API, send this header:
  Authorization: Bearer ${office.accessToken}
${holding}To stop it, press Ctrl+C or create ${stopFile}.
`);

const waitForStopFile = async () => {
  while (!existsSync(stopFile)) {
    await wait(POLL_MS);
  }
};

await Promise.race([once(process, "SIGINT"), once(process, "SIGTERM"), waitForStopFile()]);
await office.stop();
process.exit(0);
