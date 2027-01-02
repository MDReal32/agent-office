import { createHash, randomBytes } from "node:crypto";
import { DatabaseSync } from "node:sqlite";

import { OWNER_LOGIN, SESSION_LENGTH_MS } from "./const.js";

/**
 * Makes the example's owner the superadmin and answers an access token of theirs, since GitHub knows nothing of an
 * office to try.
 */
export const signOwnerIn = databaseFile => {
  const token = randomBytes(32).toString("base64url");
  const hash = createHash("sha256").update(token).digest("hex");
  const database = new DatabaseSync(databaseFile);
  database.prepare("INSERT OR IGNORE INTO superadmin (id, login) VALUES (1, ?)").run(OWNER_LOGIN);
  database
    .prepare("INSERT INTO access_tokens VALUES (?, ?, ?)")
    .run(hash, `founder-${OWNER_LOGIN}`, Date.now() + SESSION_LENGTH_MS);
  database.close();

  return token;
};
