import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { Inject, Injectable } from "@nestjs/common";

import { OFFICE_DATA_DIRECTORY } from "../workspace/const";
import { SUPERADMIN_FILE } from "./const";
import { superadminRecordSchema } from "./schema/superadmin-record.schema";

/**
 * The person who signs in to the office first becomes its superadmin, for good. Their GitHub login is
 * kept in the office's data folder, created exclusively, so two first sign-ins at once can't both win.
 */
@Injectable()
export class SuperadminService {
  private readonly file: string;

  constructor(@Inject(OFFICE_DATA_DIRECTORY) dataDirectory: string) {
    this.file = join(dataDirectory, SUPERADMIN_FILE);
  }

  /**
   * Makes `login` the superadmin when there is none yet, and answers whether `login` is the superadmin.
   */
  claim(login: string) {
    const superadmin = this.find() ?? this.create(login);
    return superadmin.toLowerCase() === login.toLowerCase();
  }

  /**
   * The superadmin's GitHub login, or null before anyone has signed in.
   */
  find() {
    try {
      return superadminRecordSchema.parse(JSON.parse(readFileSync(this.file, "utf8"))).login;
    } catch (error) {
      if (error instanceof Error && "code" in error && error.code === "ENOENT") {
        return null;
      }
      throw error;
    }
  }

  private create(login: string) {
    mkdirSync(join(this.file, ".."), { recursive: true });
    try {
      writeFileSync(this.file, `${JSON.stringify({ login })}\n`, { flag: "wx" });
      return login;
    } catch (error) {
      if (error instanceof Error && "code" in error && error.code === "EEXIST") {
        return this.find() ?? login;
      }
      throw error;
    }
  }
}
