import { CITY_PALETTE, LOT_SETBACK, PARKING_AISLE, PARKING_BAY_DEPTH, PARKING_BAY_WIDTH } from "./const";
import { ParkedCar } from "./ParkedCar";
import type { ParkingBay } from "./types/parking-bay";

interface ParkingLotProps {
  x: number;
  z: number;
  width: number;
  bays: ParkingBay[];
}

/**
 * A parking lot `width` wide centred on `x` and `z`: an asphalt pad, a painted line beside every bay,
 * and the cars parked in it.
 */
export const ParkingLot = ({ x, z, width, bays }: ParkingLotProps) => (
  <group>
    <mesh position={[x, 0.01, z]} receiveShadow>
      <boxGeometry args={[width - 2 * LOT_SETBACK, 0.02, 2 * PARKING_BAY_DEPTH + PARKING_AISLE + 1]} />
      <meshStandardMaterial color={CITY_PALETTE.lotAsphalt} roughness={0.95} />
    </mesh>
    {bays.map(bay => (
      <group key={`${bay.x}:${bay.z}`}>
        <mesh position={[bay.x - PARKING_BAY_WIDTH / 2, 0.025, bay.z]}>
          <boxGeometry args={[0.1, 0.01, PARKING_BAY_DEPTH]} />
          <meshStandardMaterial color={CITY_PALETTE.marking} />
        </mesh>
        {bay.car && <ParkedCar color={bay.car} position={[bay.x, 0.02, bay.z]} rotation={bay.rotation} />}
      </group>
    ))}
  </group>
);
