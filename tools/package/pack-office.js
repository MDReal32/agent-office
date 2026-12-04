import { mkdirSync } from "node:fs";

import { OUTPUT_DIRECTORY, PACKAGE_DIRECTORY, WRAPPER_DIRECTORY } from "./const.js";
import { copyPackageContents } from "./copy-package-contents.js";
import { packDirectory } from "./pack-directory.js";
import { removePreviousPacks } from "./remove-previous-packs.js";
import { writePackageManifest } from "./write-package-manifest.js";
import { writeWrapperPackage } from "./write-wrapper-package.js";

mkdirSync(OUTPUT_DIRECTORY, { recursive: true });
removePreviousPacks();
mkdirSync(PACKAGE_DIRECTORY, { recursive: true });
copyPackageContents(PACKAGE_DIRECTORY);
writePackageManifest(PACKAGE_DIRECTORY);
writeWrapperPackage(WRAPPER_DIRECTORY);

for (const packageDirectory of [PACKAGE_DIRECTORY, WRAPPER_DIRECTORY]) {
  process.stdout.write(`Packed ${packDirectory(packageDirectory)}\n`);
}
