import { spawnSync } from "node:child_process";

export const checkNpmLogin = () => {
  if (spawnSync("npm", ["whoami"]).status !== 0) {
    throw new Error("Nobody is signed in to npm here. Run `npm login`, then release again.");
  }
};
