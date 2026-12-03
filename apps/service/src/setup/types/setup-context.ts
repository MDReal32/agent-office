import type { Prompter } from "./prompter";

export interface SetupContext {
  prompter: Prompter;
  startDirectory: string;
  officeRoot: string;
  environment: NodeJS.ProcessEnv;
}
