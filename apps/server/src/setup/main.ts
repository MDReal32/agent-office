import { findOfficeRoot } from "../workspace/utils/find-office-root";
import { runSetup } from "./run-setup";
import { createTerminalPrompter } from "./utils/create-terminal-prompter";

const prompter = createTerminalPrompter(process.stdin, process.stdout);

try {
  await runSetup({
    prompter,
    startDirectory: process.cwd(),
    officeRoot: findOfficeRoot(import.meta.dirname),
    environment: process.env
  });
} catch (error) {
  process.stderr.write(`\n${error instanceof Error ? error.message : String(error)}\n`);
  process.exitCode = 1;
} finally {
  prompter.close();
}
