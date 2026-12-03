export class ProgramFailedError extends Error {
  constructor(program: string, args: string[], output: string) {
    super(`${program} ${args.join(" ")} failed: ${output.trim()}`);
    this.name = "ProgramFailedError";
  }
}
