import { startOffice } from "./launch/start-office";
import { isStartRefusal } from "./launch/utils/is-start-refusal";

try {
  await startOffice(process.argv.slice(2), import.meta.dirname);
} catch (error) {
  if (!isStartRefusal(error)) {
    throw error;
  }

  process.stderr.write(`${error.message}\n`);
  process.exitCode = 1;
}
