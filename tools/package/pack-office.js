import { mkdirSync, rmSync } from "node:fs";

import { OUTPUT_DIRECTORY, PACKAGE_DIRECTORY, WRAPPER_DIRECTORY } from "./const.js";
import { copyPackageContents } from "./copy-package-contents.js";
import { packDirectory } from "./pack-directory.js";
import { writePackageManifest } from "./write-package-manifest.js";
import { writeWrapperPackage } from "./write-wrapper-package.js";

rmSync(OUTPUT_DIRECTORY, { recursive: true, force: true });
mkdirSync(PACKAGE_DIRECTORY, { recursive: true });
copyPackageContents(PACKAGE_DIRECTORY);
writePackageManifest(PACKAGE_DIRECTORY);
writeWrapperPackage(WRAPPER_DIRECTORY);

for (const packageDirectory of [PACKAGE_DIRECTORY, WRAPPER_DIRECTORY]) {
  process.stdout.write(`Packed ${packDirectory(packageDirectory)}\n`);
}
