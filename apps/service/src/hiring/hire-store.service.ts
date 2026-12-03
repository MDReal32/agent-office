import type { DatabaseSync } from "node:sqlite";

import { Inject, Injectable } from "@nestjs/common";

import { DATABASE } from "../database/const";
import { hireRowSchema } from "./schema/hire-row.schema";
import type { Hire } from "./types/hire";

/**
 * Keeps the hires whose pull requests are open in the database, so a restart still shows them.
 */
@Injectable()
export class HireStoreService {
  constructor(@Inject(DATABASE) private readonly database: DatabaseSync) {}

  list() {
    return this.database
      .prepare("SELECT agent, room, pull_request_number, pull_request_url FROM hires ORDER BY rowid")
      .all()
      .map(row => {
        const { agent, room, pull_request_number, pull_request_url } = hireRowSchema.parse(row);
        return { agent, room, pullRequest: { number: pull_request_number, url: pull_request_url } } satisfies Hire;
      });
  }

  add({ agent, room, pullRequest }: Hire) {
    this.database
      .prepare(
        "INSERT OR REPLACE INTO hires (agent_id, agent, room, pull_request_number, pull_request_url) VALUES (?, ?, ?, ?, ?)"
      )
      .run(agent.id, JSON.stringify(agent), room ? JSON.stringify(room) : null, pullRequest.number, pullRequest.url);
  }

  remove(agentId: string) {
    this.database.prepare("DELETE FROM hires WHERE agent_id = ?").run(agentId);
  }
}
