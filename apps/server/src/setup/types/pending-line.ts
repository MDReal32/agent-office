export interface PendingLine {
  resolve(line: string): void;
  reject(error: Error): void;
}
