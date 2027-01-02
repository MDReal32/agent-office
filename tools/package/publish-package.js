import { execFileSync } from "node:child_process";

/**
 * Publishes a packed package. npm installs a version under the tag `latest` unless told otherwise, so
 * a prerelease, such as `1.0.0-beta.1`, goes under `next`.
 */
export const publishPackage = ({ version, file }, isDryRun) => {
  const tag = version.includes("-") ? "next" : "latest";
  const flags = isDryRun ? ["--dry-run"] : [];
  execFileSync("npm", ["publish", file, "--tag", tag, ...flags], { stdio: "inherit" });
};
