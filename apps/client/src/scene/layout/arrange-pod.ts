import { POD_COLUMN_OFFSET, POD_ROW_OFFSET } from "../const";
import type { FloorSpot } from "../types/floor-spot";
import type { Seat } from "../types/seat";

/**
 * Seats up to four people at a pod centred on `centre`. Seats fill in facing pairs: the first faces
 * +z across the pod from the second, who faces -z, then the next pair beside them. One pair stays on
 * the pod's centre line.
 */
export const arrangePod = (seatCount: number, centre: FloorSpot) =>
  Array.from({ length: seatCount }, (_, index) => {
    const column = Math.floor(index / 2);
    const facesFront = index % 2 === 0;
    const x = seatCount <= 2 ? 0 : (column - 0.5) * 2 * POD_COLUMN_OFFSET;

    return {
      x: centre.x + x,
      z: centre.z + (facesFront ? -POD_ROW_OFFSET : POD_ROW_OFFSET),
      rotation: facesFront ? Math.PI : 0
    } satisfies Seat;
  });
