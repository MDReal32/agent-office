const fs = require("node:fs");

/**
 * Some packages ship settings of an editor or an agent, which Claude Code's sandbox never lets a command
 * write. npm leaves such files out with a warning; Yarn stops the whole install, so this has it do as npm
 * does. Any other refusal still stops it.
 */
const REFUSED_BY_SANDBOX =
  /[\\/]node_modules[\\/](?:.*[\\/])?(?:\.idea|\.vscode|\.claude[\\/](?:agents|commands)|\.mcp\.json|\.gitmodules|\.gitconfig|\.bashrc|\.profile|\.ripgreprc)(?:[\\/]|$)/;
const REFUSALS = new Set(["EPERM", "EACCES"]);
const WRITES = ["mkdir", "writeFile", "copyFile", "link", "symlink", "chmod", "utimes", "lutimes", "rename"];

const leftOut = new Set();
let isInstalled = false;

function isRefused(path) {
  return typeof path === "string" && REFUSED_BY_SANDBOX.test(path);
}

function isLeftOut(path) {
  return [...leftOut].some(parent => path === parent || path.startsWith(`${parent}/`));
}

function skipRefusal(write) {
  return (...input) => {
    const target = input.slice(0, -1).findLast(isRefused);
    const answer = input.at(-1);
    if (!target || typeof answer !== "function") {
      return write(...input);
    }

    return write(...input.slice(0, -1), (error, ...result) => {
      if (REFUSALS.has(error?.code) || (error?.code === "ENOENT" && isLeftOut(target))) {
        leftOut.add(target);
        answer(null);
        return;
      }
      answer(error, ...result);
    });
  };
}

module.exports = {
  name: "agent-office-skip-refused-files",
  factory: () => {
    if (isInstalled) {
      return {};
    }
    isInstalled = true;
    for (const name of WRITES) {
      fs[name] = skipRefusal(fs[name]);
    }
    process.once("exit", () => {
      if (leftOut.size > 0) {
        process.stderr.write(
          `The sandbox left ${leftOut.size} files for editors and agents out of node_modules. Packages work without them.\n`
        );
      }
    });

    return {};
  }
};
