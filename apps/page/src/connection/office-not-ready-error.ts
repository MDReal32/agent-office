export class OfficeNotReadyError extends Error {
  constructor(reason: string) {
    super(reason);
    this.name = "OfficeNotReadyError";
  }
}
