import { AvatarFigure } from "../../avatar/AvatarFigure";
import { PALETTE } from "../../const";
import { OfficeChair } from "../OfficeChair";
import { RECEPTION_PALETTE, RECEPTIONIST_LOOK } from "./const";

const END_SIDES = [-1, 1] as const;

interface ReceptionCounterProps {
  length: number;
}

/**
 * A reception counter whose visitors stand at -z and whose receptionist sits at +z: a tall front
 * panel with a stone ledge on top for visitors to lean on, and behind it a lower work surface with a
 * monitor and keyboard turned to the receptionist, `length` long along x.
 */
export const ReceptionCounter = ({ length }: ReceptionCounterProps) => {
  const seatX = -length * 0.15;

  return (
    <group>
      <mesh position={[0, 0.53, -0.32]} castShadow receiveShadow>
        <boxGeometry args={[length, 1.06, 0.08]} />
        <meshStandardMaterial color={RECEPTION_PALETTE.counterFront} />
      </mesh>
      <mesh position={[0, 0.82, -0.365]}>
        <boxGeometry args={[length, 0.07, 0.02]} />
        <meshStandardMaterial color={RECEPTION_PALETTE.counterStripe} />
      </mesh>
      <mesh position={[0, 1.085, -0.27]} castShadow>
        <boxGeometry args={[length + 0.12, 0.05, 0.34]} />
        <meshStandardMaterial color={RECEPTION_PALETTE.stone} roughness={0.4} />
      </mesh>
      <mesh position={[0, 0.74, 0.05]} castShadow receiveShadow>
        <boxGeometry args={[length, 0.05, 0.7]} />
        <meshStandardMaterial color={PALETTE.deskTop} />
      </mesh>
      {END_SIDES.map(side => (
        <mesh key={side} position={[(side * length) / 2, 0.53, 0.03]} castShadow>
          <boxGeometry args={[0.07, 1.06, 0.74]} />
          <meshStandardMaterial color={RECEPTION_PALETTE.counterFront} />
        </mesh>
      ))}
      <group position={[seatX, 0.765, -0.05]}>
        <mesh position={[0, 0.12, 0]}>
          <boxGeometry args={[0.06, 0.24, 0.06]} />
          <meshStandardMaterial color={PALETTE.monitor} />
        </mesh>
        <mesh position={[0, 0.34, 0]} castShadow>
          <boxGeometry args={[0.6, 0.36, 0.04]} />
          <meshStandardMaterial color={PALETTE.monitor} />
        </mesh>
        <mesh position={[0, 0.34, 0.025]}>
          <planeGeometry args={[0.54, 0.3]} />
          <meshStandardMaterial color={PALETTE.screen} emissive={PALETTE.screen} emissiveIntensity={0.6} />
        </mesh>
      </group>
      <mesh position={[seatX, 0.775, 0.25]}>
        <boxGeometry args={[0.46, 0.02, 0.15]} />
        <meshStandardMaterial color={PALETTE.monitor} />
      </mesh>
      <group position={[seatX, 0, 0.78]}>
        <OfficeChair />
        <AvatarFigure look={RECEPTIONIST_LOOK} gender="female" working={false} />
      </group>
    </group>
  );
};
