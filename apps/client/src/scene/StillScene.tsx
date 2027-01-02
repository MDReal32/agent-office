import { memo } from "react";

import { HallLights } from "./building/HallLights";
import { OfficeBuilding } from "./building/OfficeBuilding";
import { Surroundings } from "./city/Surroundings";
import { BUILDING_MARGIN } from "./const";
import { FacilityBlock } from "./FacilityBlock";
import type { layoutFloorPlan } from "./layout/layout-floor-plan";
import { MergedMeshes } from "./merge/MergedMeshes";
import { RoomBlock } from "./RoomBlock";

interface StillSceneProps {
  floor: ReturnType<typeof layoutFloorPlan>;
}

/**
 * All but the desks: the city, the building and its rooms, which change only with the floor plan.
 */
export const StillScene = memo(({ floor }: StillSceneProps) => {
  const width = floor.width + 2 * BUILDING_MARGIN;
  const depth = floor.depth + 2 * BUILDING_MARGIN;

  return (
    <MergedMeshes>
      <Surroundings width={width} depth={depth} entranceX={floor.entranceX} />
      <OfficeBuilding width={width} depth={depth} entranceX={floor.entranceX} />
      <HallLights width={floor.width} z={floor.hallZ} />
      {floor.rooms.map(layout => (
        <RoomBlock key={layout.room.id} layout={layout} />
      ))}
      {floor.facilities.map(layout => (
        <FacilityBlock key={layout.kind} layout={layout} />
      ))}
    </MergedMeshes>
  );
});
