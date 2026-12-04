import { cpSync } from "node:fs";
import { join } from "node:path";

import { LEFT_OUT_FILE, PACKAGE_CONTENTS, REPOSITORY_ROOT } from "./const.js";

export const copyPackageContents = packageDirectory => {
  for (const path of PACKAGE_CONTENTS) {
    cpSync(join(REPOSITORY_ROOT, path), join(packageDirectory, path), {
      recursive: true,
      filter: source => !LEFT_OUT_FILE.test(source)
    });
  }
};
