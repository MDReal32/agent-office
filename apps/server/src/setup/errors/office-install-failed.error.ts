export class OfficeInstallFailedError extends Error {
  constructor(command: string, exitCode: number | null) {
    super(
      `installing the office failed (\`${command}\` ended with ${exitCode ?? "a signal"}); run it yourself, then setup again`
    );
    this.name = "OfficeInstallFailedError";
  }
}
