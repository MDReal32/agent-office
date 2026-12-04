/**
 * Runs a program in `cwd` and answers with what it printed, or rejects with what it printed on error.
 */
export type RunProgram = (program: string, args: string[], cwd: string) => Promise<string>;
