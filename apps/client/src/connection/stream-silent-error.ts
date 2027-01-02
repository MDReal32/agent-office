export class StreamSilentError extends Error {
  constructor(silenceMs: number) {
    super(`The office sent nothing for ${silenceMs / 1000} seconds.`);
    this.name = "StreamSilentError";
  }
}
