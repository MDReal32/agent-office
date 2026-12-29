import { OrbitControls } from "@react-three/drei";
import { Canvas } from "@react-three/fiber";
import { memo, useMemo } from "react";

import type { OfficeState } from "../office-state/types/office-state";
import { AnimationTicker } from "./AnimationTicker";
import { HallLights } from "./building/HallLights";
import { OfficeBuilding } from "./building/OfficeBuilding";
import { CameraFit } from "./CameraFit";
import { CITY_PALETTE } from "./city/const";
import { Surroundings } from "./city/Surroundings";
import { BUILDING_MARGIN, PALETTE } from "./const";
import { DeskStation } from "./DeskStation";
import { FacilityBlock } from "./FacilityBlock";
import { layoutFloorPlan } from "./layout/layout-floor-plan";
import { RoomBlock } from "./RoomBlock";
import { ShadowRefresh } from "./ShadowRefresh";

interface OfficeCanvasProps {
  office: OfficeState;
  selectedId: string | null;
  onSelect: (occupantId: string | null) => void;
}

/**
 * Draws the office from its state alone and reports clicks, so the renderer can be replaced without
 * touching the connection or the panels. Desk labels and room signs are drawn inside the scene, so
 * they shrink with distance, hide behind walls and never spill over the side panel. The canvas draws
 * only when something changes, so an idle office costs the GPU nothing. It takes no part in what the panels
 * do, since each of its renders draws the whole scene and its shadows again.
 */
export const OfficeCanvas = memo(({ office, selectedId, onSelect }: OfficeCanvasProps) => {
  const occupants = useMemo(() => [...office.desks.values()].map(({ occupant }) => occupant), [office.desks]);
  const floor = useMemo(() => layoutFloorPlan(office.rooms, occupants), [office.rooms, occupants]);
  const anyoneWorking = useMemo(
    () => [...office.desks.values()].some(desk => desk.present && desk.status === "working"),
    [office.desks]
  );
  const buildingWidth = floor.width + 2 * BUILDING_MARGIN;
  const buildingDepth = floor.depth + 2 * BUILDING_MARGIN;
  const shadowReach = Math.max(buildingWidth, buildingDepth);

  return (
    <div className="h-full w-full select-none [-webkit-tap-highlight-color:transparent] [-webkit-touch-callout:none]">
      <Canvas
        frameloop="demand"
        shadows="percentage"
        dpr={[1, 1.5]}
        camera={{ fov: 45 }}
        onPointerMissed={() => onSelect(null)}
      >
        <color attach="background" args={[PALETTE.sky]} />
        <fog attach="fog" args={[PALETTE.sky, shadowReach * 2, shadowReach * 5]} />
        <CameraFit width={buildingWidth} depth={buildingDepth} />
        <AnimationTicker running={anyoneWorking} />
        <ShadowRefresh />
        <hemisphereLight args={[PALETTE.sky, CITY_PALETTE.sidewalk, 1.1]} />
        <directionalLight
          position={[shadowReach * 0.4, shadowReach * 0.9, shadowReach * 0.5]}
          intensity={2.2}
          color="#fff4e0"
          castShadow
          shadow-mapSize={[2048, 2048]}
          shadow-bias={-0.0004}
          shadow-camera-left={-shadowReach}
          shadow-camera-right={shadowReach}
          shadow-camera-top={shadowReach}
          shadow-camera-bottom={-shadowReach}
          shadow-camera-far={shadowReach * 4}
        />
        <Surroundings width={buildingWidth} depth={buildingDepth} entranceX={floor.entranceX} />
        <OfficeBuilding width={buildingWidth} depth={buildingDepth} entranceX={floor.entranceX} />
        <HallLights width={floor.width} z={floor.hallZ} />
        {floor.rooms.map(layout => (
          <RoomBlock key={layout.room.id} layout={layout} />
        ))}
        {floor.facilities.map(layout => (
          <FacilityBlock key={layout.kind} layout={layout} />
        ))}
        {floor.rooms.flatMap(({ desks }) =>
          desks.flatMap(deskLayout => {
            const desk = office.desks.get(deskLayout.occupantId);
            return desk
              ? [
                  <DeskStation
                    key={deskLayout.occupantId}
                    layout={deskLayout}
                    desk={desk}
                    selected={deskLayout.occupantId === selectedId}
                    onSelect={onSelect}
                  />
                ]
              : [];
          })
        )}
        <OrbitControls makeDefault maxPolarAngle={Math.PI / 2.3} minDistance={8} maxDistance={shadowReach * 2.5} />
      </Canvas>
    </div>
  );
});
