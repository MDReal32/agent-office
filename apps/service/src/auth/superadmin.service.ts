import type { DatabaseSync } from "node:sqlite";

import { Inject, Injectable } from "@nestjs/common";

import { DATABASE } from "../database/const";
import { superadminRecordSchema } from "./schema/superadmin-record.schema";

/**
 * The person who signs in to the office first becomes its superadmin, for good. Their GitHub login is
 * kept in the database's one superadmin row, which the first claim writes, so two first sign-ins at once
 * can't both win.
 */
@Injectable()
export class SuperadminService {
  constructor(@Inject(DATABASE) private readonly database: DatabaseSync) {}

  /**
   * Makes `login` the superadmin when there is none yet, and answers whether `login` is the superadmin.
   */
  claim(login: string) {
    this.database.prepare("INSERT INTO superadmin (id, login) VALUES (1, ?) ON CONFLICT (id) DO NOTHING").run(login);

    return this.find()?.toLowerCase() === login.toLowerCase();
  }

  /**
   * The superadmin's GitHub login, or null before anyone has signed in.
   */
  find() {
    const row = this.database.prepare("SELECT login FROM superadmin WHERE id = 1").get();

    return row ? superadminRecordSchema.parse(row).login : null;
  }
}
