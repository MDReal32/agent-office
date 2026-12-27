import type { IdeaState } from "./idea-state";

export interface IdeaOverview {
  id: number;
  project: string;
  title: string;
  text: string;
  state: IdeaState;
}
