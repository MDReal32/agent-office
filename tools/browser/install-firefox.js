import { execFileSync } from "node:child_process";

/**
 * `--no-remove` keeps the browsers other Playwright installs on this machine use.
 */
export const installFirefox = mcpPackage => {
  execFileSync("npx", ["-y", mcpPackage, "install-browser", "firefox", "--no-remove"], {
    stdio: "inherit",
    shell: process.platform === "win32"
  });
};
