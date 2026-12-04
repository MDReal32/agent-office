import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { PersonFileInvalidError } from "../errors/person-file-invalid.error";
import { readPerson } from "./read-person";

const LOOK_JSON =
  '{"skin": "#c98e64", "hair": "short", "hairColor": "#1c1410", "top": "#0f766e", "bottom": "#1e293b", "glasses": false, "beard": true}';

describe("readPerson", () => {
  let sandbox: string;

  beforeEach(() => {
    sandbox = mkdtempSync(join(tmpdir(), "office-person-"));
  });

  afterEach(() => {
    rmSync(sandbox, { recursive: true, force: true });
  });

  const writeAgentFile = (frontmatter: string) => {
    const path = join(sandbox, "po-proxy.md");
    writeFileSync(path, `---\nname: po-proxy\n${frontmatter}---\n\nYou are the PO proxy.\n`);
    return path;
  };

  it("reads the person block, with its look written as JSON", () => {
    const path = writeAgentFile(`person:\n  name: Rashad\n  gender: male\n  look: ${LOOK_JSON}\n`);

    expect(readPerson(path)).toEqual({
      name: "Rashad",
      gender: "male",
      look: {
        skin: "#c98e64",
        hair: "short",
        hairColor: "#1c1410",
        top: "#0f766e",
        bottom: "#1e293b",
        glasses: false,
        beard: true
      }
    });
  });

  it("gives null for a file with no person block", () => {
    expect(readPerson(writeAgentFile(""))).toBeNull();
  });

  it("gives null for a file that is not there", () => {
    expect(readPerson(join(sandbox, "Explore.md"))).toBeNull();
  });

  it("fails on a person block with a look it can't draw", () => {
    const path = writeAgentFile(
      `person:\n  name: Rashad\n  gender: male\n  look: ${LOOK_JSON.replace('"short"', '"mohawk"')}\n`
    );

    expect(() => readPerson(path)).toThrow(PersonFileInvalidError);
  });
});
