import { execFileSync } from "node:child_process";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import { OUTPUT_DIRECTORY, PACKAGE_DIRECTORY, PACKAGE_NAME } from "./const.js";
import { copyPackageContents } from "./copy-package-contents.js";
import { writePackageManifest } from "./write-package-manifest.js";

rmSync(OUTPUT_DIRECTORY, { recursive: true, force: true });
mkdirSync(PACKAGE_DIRECTORY, { recursive: true });
copyPackageContents(PACKAGE_DIRECTORY);
const version = writePackageManifest(PACKAGE_DIRECTORY);
execFileSync("npm", ["pack", "--silent", "--pack-destination", OUTPUT_DIRECTORY], { cwd: PACKAGE_DIRECTORY });

process.stdout.write(`Packed ${join(OUTPUT_DIRECTORY, `${PACKAGE_NAME}-${version}.tgz`)}\n`);
