import { packOffice } from "./pack-office.js";

for (const { name, version, file } of packOffice()) {
  process.stdout.write(`Packed ${name}@${version}: ${file}\n`);
}
