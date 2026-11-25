import type { Gender } from "./gender";
import type { PersonLook } from "./person-look";

export interface Person {
  name: string;
  gender: Gender;
  look: PersonLook;
}
