import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { Inject, Injectable } from "@nestjs/common";

import { OFFICE_DATA_DIRECTORY } from "../workspace/const";
import { HIRES_FILE } from "./const";
import { hiresSchema } from "./schema/hires.schema";
import type { Hire } from "./types/hire";

/**
 * Keeps the hires whose pull requests are open in the office's data, so a restart still shows them.
 */
@Injectable()
export class HireStoreService {
  private readonly file: string;

  constructor(@Inject(OFFICE_DATA_DIRECTORY) private readonly dataDirectory: string) {
    this.file = join(dataDirectory, HIRES_FILE);
  }

  list() {
    if (!existsSync(this.file)) {
      return [];
    }

    return hiresSchema.parse(JSON.parse(readFileSync(this.file, "utf8")));
  }

  add(hire: Hire) {
    this.write([...this.list().filter(({ agent }) => agent.id !== hire.agent.id), hire]);
  }

  remove(agentId: string) {
    this.write(this.list().filter(({ agent }) => agent.id !== agentId));
  }

  private write(hires: Hire[]) {
    mkdirSync(this.dataDirectory, { recursive: true });
    writeFileSync(this.file, `${JSON.stringify(hires, null, 2)}\n`);
  }
}
