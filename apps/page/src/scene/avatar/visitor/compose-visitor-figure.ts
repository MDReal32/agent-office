import { GENDER } from "@example-org/office-api";

import { VISITOR_PARTS } from "./const";
import { createDraw } from "./create-draw";
import { nameHash } from "./name-hash";

/**
 * Puts a visitor's figure together from the visitor parts its name picks.
 */
export const composeVisitorFigure = (agentName: string) => {
  const draw = createDraw(nameHash(agentName));
  const gender = draw(VISITOR_PARTS.genders);
  const look = {
    skin: draw(VISITOR_PARTS.skins),
    hair: draw(VISITOR_PARTS.hair[gender]),
    hairColor: draw(VISITOR_PARTS.hairColors),
    top: draw(VISITOR_PARTS.tops),
    bottom: draw(VISITOR_PARTS.bottoms),
    glasses: draw(VISITOR_PARTS.glasses),
    beard: draw(VISITOR_PARTS.beard) && gender === GENDER.male
  };

  return { gender, look };
};
