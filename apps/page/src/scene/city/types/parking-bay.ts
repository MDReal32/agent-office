/**
 * One bay of a parking lot, the car in it, if any, given by its colour, nose towards the aisle.
 */
export interface ParkingBay {
  x: number;
  z: number;
  rotation: number;
  car: string | null;
}
