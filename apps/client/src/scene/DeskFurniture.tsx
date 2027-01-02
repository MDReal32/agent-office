import { memo } from "react";

import { CHAIR_POSITION, DESK_POSITION } from "./const";
import { OfficeChair } from "./furniture/OfficeChair";
import { OfficeDesk } from "./furniture/OfficeDesk";
import { MergedMeshes } from "./merge/MergedMeshes";

/**
 * The desk and chair of a station, which stay as they are whatever their occupant does.
 */
export const DeskFurniture = memo(() => (
  <MergedMeshes>
    <group position={DESK_POSITION}>
      <OfficeDesk />
    </group>
    <group position={CHAIR_POSITION}>
      <OfficeChair />
    </group>
  </MergedMeshes>
));
