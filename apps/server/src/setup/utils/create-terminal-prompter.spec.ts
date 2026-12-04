import { PassThrough } from "node:stream";

import { describe, expect, it } from "vitest";

import { SetupStoppedError } from "../errors/setup-stopped.error";
import { createTerminalPrompter } from "./create-terminal-prompter";

const createTerminal = () => {
  const input = new PassThrough();
  const output = new PassThrough();
  const written: string[] = [];
  output.on("data", chunk => written.push(String(chunk)));

  return { input, output, written, prompter: createTerminalPrompter(input, output) };
};

describe("createTerminalPrompter", () => {
  it("shows the default and takes it for an empty answer", async () => {
    const { input, written, prompter } = createTerminal();
    const answer = prompter.ask("GitHub host", "github.com");
    input.write("\n");

    await expect(answer).resolves.toBe("github.com");
    expect(written.join("")).toContain("GitHub host [github.com]: ");
  });

  it("keeps a saved secret on an empty answer, and never writes a typed one", async () => {
    const { input, written, prompter } = createTerminal();
    const kept = prompter.askSecret("Client secret", true);
    input.write("\n");
    await expect(kept).resolves.toBeNull();

    const typed = prompter.askSecret("Client secret", true);
    input.write("typed-secret\n");
    await expect(typed).resolves.toBe("typed-secret");
    expect(written.join("")).not.toContain("typed-secret");
  });

  it("picks a choice by its number", async () => {
    const { input, written, prompter } = createTerminal();
    const choice = prompter.choose(
      "Claude sign-in",
      [
        { value: "login", label: "Login" },
        { value: "token", label: "Token" }
      ],
      "login"
    );
    input.write("2\n");

    await expect(choice).resolves.toBe("token");
    expect(written.join("")).toContain("Claude sign-in [1]: ");
  });

  it("keeps answers pasted ahead for the questions they belong to", async () => {
    const { input, prompter } = createTerminal();
    input.write("http://localhost:4100\ngithub.example.com\n");

    await expect(prompter.ask("Office address")).resolves.toBe("http://localhost:4100");
    await expect(prompter.ask("GitHub host")).resolves.toBe("github.example.com");
  });

  it("answers from lines piped in whole, then stops when they run out", async () => {
    const { input, written, prompter } = createTerminal();
    input.end("http://localhost:4100\nsecret\n");
    await new Promise(resolve => setImmediate(resolve));

    await expect(prompter.ask("Office address")).resolves.toBe("http://localhost:4100");
    await expect(prompter.askSecret("Client secret", false)).resolves.toBe("secret");
    await expect(prompter.ask("GitHub host")).rejects.toThrow(SetupStoppedError);
    expect(written.join("")).toContain("Client secret: ");
    expect(written.join("")).not.toContain("secret\n");
  });

  it("stops setup when the input ends", async () => {
    const { input, prompter } = createTerminal();
    const answer = prompter.ask("Office address");
    input.end();

    await expect(answer).rejects.toThrow(SetupStoppedError);
  });
});
