export class PersonFileInvalidError extends Error {
  constructor(path: string, reason: string) {
    super(`the person in ${path} is not valid: ${reason}`);
    this.name = "PersonFileInvalidError";
  }
}
