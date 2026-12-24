import { checkNpmLogin } from "./check-npm-login.js";
import { isPublished } from "./is-published.js";
import { packOffice } from "./pack-office.js";
import { publishPackage } from "./publish-package.js";

/**
 * Packs the office and publishes its packages to npm, each after the ones it depends on. A release
 * that stopped halfway is finished by running it again. `--dry-run` publishes nothing.
 */
const isDryRun = process.argv.includes("--dry-run");

if (!isDryRun) {
  checkNpmLogin();
}

for (const officePackage of packOffice()) {
  const label = `${officePackage.name}@${officePackage.version}`;
  if (isPublished(officePackage)) {
    process.stdout.write(`${label} is published already\n`);
    continue;
  }
  publishPackage(officePackage, isDryRun);
  process.stdout.write(`${isDryRun ? "Would publish" : "Published"} ${label}\n`);
}
