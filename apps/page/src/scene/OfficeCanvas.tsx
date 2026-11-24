import { OrbitControls } from "@react-three/drei";
import { Canvas } from "@react-three/fiber";
import { useMemo, useState } from "react";

import type { OfficeState } from "../office-state/types/office-state";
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

interface OfficeCanvasProps {
  office: OfficeState;
  selectedId: string | null;
  onSelect: (occupantId: string | null) => void;
}

/**
 * Draws the office from its state alone and reports clicks, so the renderer can be replaced without
 * touching the connection or the panels.
 *
 * Every drei `Html` label portals into one element that exists before the canvas mounts. Without a
 * fixed portal, drei recreates a label's DOM root once the canvas connects its events, and a label
 * whose props never change again is left empty. The layer clips its labels and keeps their z-index to
 * itself, so a room panned under the side panel doesn't draw its signs over it.
 */
export const OfficeCanvas = ({ office, selectedId, onSelect }: OfficeCanvasProps) => {
  const [labelElement, setLabelElement] = useState<HTMLDivElement | null>(null);
  const labelLayer = useMemo(() => (labelElement ? { current: labelElement } : null), [labelElement]);
  const occupants = useMemo(() => Object.values(office.desks).map(({ occupant }) => occupant), [office.desks]);
  const floor = useMemo(() => layoutFloorPlan(office.rooms, occupants), [office.rooms, occupants]);
  const buildingWidth = floor.width + 2 * BUILDING_MARGIN;
  const buildingDepth = floor.depth + 2 * BUILDING_MARGIN;
  const shadowReach = Math.max(buildingWidth, buildingDepth);

  return (
    <div ref={setLabelElement} className="relative isolate h-full w-full overflow-hidden">
      {labelLayer && (
        <Canvas shadows="percentage" dpr={[1, 2]} camera={{ fov: 45 }} onPointerMissed={() => onSelect(null)}>
          <color attach="background" args={[PALETTE.sky]} />
          <fog attach="fog" args={[PALETTE.sky, shadowReach * 2, shadowReach * 5]} />
          <CameraFit width={buildingWidth} depth={buildingDepth} />
          <hemisphereLight args={[PALETTE.sky, CITY_PALETTE.sidewalk, 1.1]} />
          <directionalLight
            position={[shadowReach * 0.4, shadowReach * 0.9, shadowReach * 0.5]}
            intensity={2.2}
            color="#fff4e0"
            castShadow
            shadow-mapSize={[4096, 4096]}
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
            <RoomBlock key={layout.room.id} layout={layout} labelLayer={labelLayer} />
          ))}
          {floor.facilities.map(layout => (
            <FacilityBlock key={layout.kind} layout={layout} labelLayer={labelLayer} />
          ))}
          {floor.rooms.flatMap(({ desks }) =>
            desks.flatMap(deskLayout => {
              const desk = office.desks[deskLayout.occupantId];
              return desk
                ? [
                    <DeskStation
                      key={deskLayout.occupantId}
                      layout={deskLayout}
                      desk={desk}
                      selected={deskLayout.occupantId === selectedId}
                      onSelect={onSelect}
                      labelLayer={labelLayer}
                    />
                  ]
                : [];
            })
          )}
          <OrbitControls makeDefault maxPolarAngle={Math.PI / 2.3} minDistance={8} maxDistance={shadowReach * 2.5} />
        </Canvas>
      )}
    </div>
  );
};
