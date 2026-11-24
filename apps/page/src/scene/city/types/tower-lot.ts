/**
 * A neighbouring building: its footprint's centre and size, how tall it is, and its facade, either
 * stone with ribbon windows or a glass tower.
 */
export interface TowerLot {
  x: number;
  z: number;
  width: number;
  depth: number;
  height: number;
  color: string;
  glassy: boolean;
}
