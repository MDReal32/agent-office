import { mkdirSync, rmSync } from "node:fs";

import { buildExecutable } from "./build-executable.js";
import { PACKAGES_DIRECTORY } from "./constants.js";
import { findBuildablePlatforms } from "./find-buildable-platforms.js";
import { packDirectory } from "./pack-directory.js";
import { readOfficeVersion } from "./read-office-version.js";
import { writeCliPackage } from "./write-cli-package.js";
import { writePlatformPackage } from "./write-platform-package.js";
import { writePluginPackage } from "./write-plugin-package.js";
import { writeWrapperPackage } from "./write-wrapper-package.js";

/**
 * Builds the office for every platform this machine can and packs its packages, each after the ones it
 * depends on. Answers them in that order.
 */
export const packOffice = () => {
  const version = readOfficeVersion();
  const platforms = findBuildablePlatforms();
  const executables = platforms.map(platform => [platform, buildExecutable(platform)]);

  rmSync(PACKAGES_DIRECTORY, { recursive: true, force: true });
  mkdirSync(PACKAGES_DIRECTORY, { recursive: true });
  const directories = [
    ...executables.map(([platform, executable]) => writePlatformPackage(platform, executable, version)),
    writePluginPackage(version),
    writeCliPackage(platforms, version),
    writeWrapperPackage(version)
  ];

  return directories.map(packDirectory);
};
