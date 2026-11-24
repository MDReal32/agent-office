import { OrbitControls } from "@react-three/drei";
import { Canvas } from "@react-three/fiber";
import { useMemo, useState } from "react";

import type { OfficeState } from "../office-state/types/office-state";
import { CameraFit } from "./CameraFit";
import { BACKGROUND_COLOR, GROUND_COLOR } from "./const";
import { DeskStation } from "./DeskStation";
import { layoutFloorPlan } from "./layout/layout-floor-plan";
import { measureOffice } from "./layout/measure-office";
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
  const layouts = useMemo(() => layoutFloorPlan(office.rooms, occupants), [office.rooms, occupants]);
  const { width, depth } = useMemo(() => measureOffice(layouts), [layouts]);

  return (
    <div ref={setLabelElement} className="relative isolate h-full w-full overflow-hidden">
      {labelLayer && (
        <Canvas shadows="percentage" dpr={[1, 2]} camera={{ fov: 45 }} onPointerMissed={() => onSelect(null)}>
          <color attach="background" args={[BACKGROUND_COLOR]} />
          <CameraFit width={width} depth={depth} />
          <ambientLight intensity={1.1} />
          <directionalLight position={[12, 24, 14]} intensity={2} castShadow shadow-mapSize={[2048, 2048]} />
          <mesh rotation={[-Math.PI / 2, 0, 0]} receiveShadow>
            <planeGeometry args={[200, 200]} />
            <meshStandardMaterial color={GROUND_COLOR} />
          </mesh>
          {layouts.map(layout => (
            <RoomBlock key={layout.room.id} layout={layout} labelLayer={labelLayer} />
          ))}
          {layouts.flatMap(({ desks }) =>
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
          <OrbitControls makeDefault maxPolarAngle={Math.PI / 2.3} minDistance={8} maxDistance={90} />
        </Canvas>
      )}
    </div>
  );
};
