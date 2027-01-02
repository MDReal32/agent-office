import type { Room } from "@agent-office/api";
import { OrbitControls } from "@react-three/drei";
import { Canvas } from "@react-three/fiber";
import { memo, useMemo } from "react";

import type { DeskState } from "../office-state/types/desk-state";
import { AnimationTicker } from "./AnimationTicker";
import { CameraFit } from "./CameraFit";
import { CITY_PALETTE } from "./city/const";
import { BUILDING_MARGIN, PALETTE } from "./const";
import { DeskStation } from "./DeskStation";
import { layoutFloorPlan } from "./layout/layout-floor-plan";
import { ShadowRefresh } from "./ShadowRefresh";
import { StillScene } from "./StillScene";
import { useSameItems } from "./use-same-items";

interface OfficeCanvasProps {
  rooms: Room[];
  desks: ReadonlyMap<string, DeskState>;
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
export const OfficeCanvas = memo(({ rooms, desks: stations, selectedId, onSelect }: OfficeCanvasProps) => {
  const occupants = useSameItems([...stations.values()].map(({ occupant }) => occupant));
  const floor = useMemo(() => layoutFloorPlan(rooms, occupants), [rooms, occupants]);
  const anyoneWorking = useMemo(
    () => [...stations.values()].some(desk => desk.present && desk.status === "working"),
    [stations]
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
        <StillScene floor={floor} />
        {floor.rooms.flatMap(({ desks }) =>
          desks.flatMap(deskLayout => {
            const desk = stations.get(deskLayout.occupantId);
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
