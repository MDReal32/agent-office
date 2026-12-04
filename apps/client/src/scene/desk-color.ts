import type { DeskState } from "../office-state/types/desk-state";
import { PERSON_COLOR, STATUS_COLOR } from "./const";

export const deskColor = ({ occupant, status }: DeskState) =>
  occupant.kind === "person" && status === "idle" ? PERSON_COLOR : STATUS_COLOR[status];
