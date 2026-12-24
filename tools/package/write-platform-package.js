import { chmodSync, copyFileSync, mkdirSync } from "node:fs";
import { basename, join } from "node:path";

import { PACKAGES_DIRECTORY } from "./constants.js";
import { platformPackageName } from "./platform-package-name.js";
import { writeManifest } from "./write-manifest.js";

/**
 * The package holding the executable for one platform, which npm installs on that platform only. Yarn's
 * Plug'n'Play has to unpack it, since an executable doesn't run from inside an archive.
 */
export const writePlatformPackage = (platform, executable, version) => {
  const { os, cpu } = platform;
  const directory = join(PACKAGES_DIRECTORY, `cli-${os}-${cpu}`);
  const file = join(directory, "bin", basename(executable));
  mkdirSync(join(directory, "bin"), { recursive: true });
  copyFileSync(executable, file);
  chmodSync(file, 0o755);
  writeManifest(directory, {
    name: platformPackageName(platform),
    version,
    description: `The agent office's executable for ${os} ${cpu}.`,
    os: [os],
    cpu: [cpu],
    preferUnplugged: true
  });

  return directory;
};
