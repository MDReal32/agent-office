import { execFileSync, spawn } from "node:child_process";
import { parseArgs } from "node:util";

import { OFFICE_EXECUTABLE, REPOSITORY_ROOT } from "./const.js";
import { prepareTryFolder } from "./prepare-try-folder.js";
import { signOwnerIn } from "./sign-owner-in.js";
import { waitForOffice } from "./wait-for-office.js";

const { values } = parseArgs({ options: { port: { type: "string", default: "3700" } } });
const url = `http://localhost:${values.port}`;

execFileSync("cargo", ["build", "--locked", "--package", "agent-office"], { cwd: REPOSITORY_ROOT, stdio: "inherit" });
const { home, workspace, databaseFile } = prepareTryFolder(values.port);

const office = spawn(OFFICE_EXECUTABLE, ["--no-open"], {
  cwd: workspace,
  stdio: "inherit",
  env: {
    PATH: process.env.PATH,
    HOME: home,
    AGENT_OFFICE_URL: url,
    AGENT_OFFICE_GITHUB_CLIENT_ID: "try-office",
    AGENT_OFFICE_GITHUB_CLIENT_SECRET: "try-office"
  }
});
for (const signal of ["SIGINT", "SIGTERM"]) {
  process.on(signal, () => office.kill(signal));
}
office.on("exit", code => process.exit(code ?? 0));
process.on("exit", () => office.kill());

await waitForOffice(url);
const accessToken = signOwnerIn(databaseFile);
const session = JSON.stringify({ accessToken, superadmin: true });
process.stdout.write(`
The office to try is open at ${url}, in ${workspace}.
To sign in as its owner, open it, run this in the page and reload it:
  sessionStorage.setItem("agent-office.session", ${JSON.stringify(session)})
For its API, send this header:
  Authorization: Bearer ${accessToken}
Its Claude Code is a stand-in that gives every message the same kind of answer, and it has no Discord.
Each start begins anew. Stop it with Ctrl+C.
`);
