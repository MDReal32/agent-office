import { execFileSync } from "node:child_process";

import { PLATFORMS } from "./platforms.js";

/**
 * The platforms this machine builds the office for: those whose Rust target is installed, which
 * `rustup target add <target>` does.
 */
export const findBuildablePlatforms = () => {
  const installed = execFileSync("rustup", ["target", "list", "--installed"], { encoding: "utf8" }).split("\n");

  return PLATFORMS.filter(({ rustTarget }) => installed.includes(rustTarget));
};
