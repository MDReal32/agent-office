export class SetupStoppedError extends Error {
  constructor(options?: ErrorOptions) {
    super("Setup stopped. Nothing was saved.", options);
    this.name = "SetupStoppedError";
  }
}
