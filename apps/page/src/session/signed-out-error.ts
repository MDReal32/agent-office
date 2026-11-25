export class SignedOutError extends Error {
  constructor(reason: string) {
    super(reason);
    this.name = "SignedOutError";
  }
}
