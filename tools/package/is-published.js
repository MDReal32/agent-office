import { spawnSync } from "node:child_process";

/**
 * Whether the registry has a package at this version already, which it never takes twice.
 */
export const isPublished = ({ name, version }) => {
  const { status, stdout, stderr } = spawnSync("npm", ["view", `${name}@${version}`, "version"], { encoding: "utf8" });
  if (status === 0) {
    return stdout.trim() === version;
  }
  if (stderr.includes("E404")) {
    return false;
  }

  throw new Error(`Couldn't ask the registry about ${name}@${version}:\n${stderr}`);
};
