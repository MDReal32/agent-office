import { SpaceShell } from "./building/SpaceShell";
import { FACILITY_FLOOR_COLOR, FACILITY_NAME } from "./const";
import { KitchenCorner } from "./furniture/KitchenCorner";
import { MeetingTable } from "./furniture/MeetingTable";
import { RestroomStalls } from "./furniture/RestroomStalls";
import { ReceptionArea } from "./furniture/reception/ReceptionArea";
import { SpaceSign } from "./SpaceSign";
import type { FacilityLayout } from "./types/facility-layout";

interface FacilityBlockProps {
  layout: FacilityLayout;
}

/**
 * A shared space with its own furniture and sign. The reception, which the entrance names, has
 * neither walls nor a sign.
 */
export const FacilityBlock = ({ layout }: FacilityBlockProps) => {
  const { kind, width, depth, opening } = layout;

  if (kind === "reception") {
    return (
      <SpaceShell footprint={layout} floorColor={FACILITY_FLOOR_COLOR.reception} walled={false} frosted={false}>
        <ReceptionArea width={width} depth={depth} />
      </SpaceShell>
    );
  }

  return (
    <SpaceShell footprint={layout} floorColor={FACILITY_FLOOR_COLOR[kind]} walled frosted={kind === "restrooms"}>
      {kind === "meeting" && <MeetingTable width={width} depth={depth} />}
      {kind === "kitchen" && <KitchenCorner width={width} depth={depth} />}
      {kind === "restrooms" && (
        <RestroomStalls width={width} depth={depth} vanitySide={opening.kind === "door" && opening.x > 0 ? -1 : 1} />
      )}
      <SpaceSign name={FACILITY_NAME[kind]} x={0} z={depth / 2} />
    </SpaceShell>
  );
};
