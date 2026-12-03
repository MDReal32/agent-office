import type { DatabaseSync } from "node:sqlite";

import { Inject, Injectable, type OnApplicationShutdown } from "@nestjs/common";

import { DATABASE } from "./const";

@Injectable()
export class DatabaseCloserService implements OnApplicationShutdown {
  constructor(@Inject(DATABASE) private readonly database: DatabaseSync) {}

  onApplicationShutdown() {
    if (this.database.isOpen) {
      this.database.close();
    }
  }
}
