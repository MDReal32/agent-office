import { DOOR_HEIGHT, DOOR_SWING, DOOR_WIDTH, PALETTE, PARTITION_HEIGHT } from "../const";

interface GlassDoorProps {
  x: number;
  z: number;
  frosted: boolean;
}

/**
 * A pair of glass doors in a wall along the x axis, framed in aluminium and swung open into the room,
 * which lies towards -z.
 */
export const GlassDoor = ({ x, z, frosted }: GlassDoorProps) => {
  const leafWidth = DOOR_WIDTH / 2 - 0.05;

  return (
    <group position={[x, 0, z]}>
      {[-1, 1].map(side => (
        <group key={side}>
          <mesh position={[(side * DOOR_WIDTH) / 2, PARTITION_HEIGHT / 2, 0]} castShadow>
            <boxGeometry args={[0.08, PARTITION_HEIGHT, 0.1]} />
            <meshStandardMaterial color={PALETTE.aluminium} metalness={0.5} roughness={0.4} />
          </mesh>
          <group position={[(side * DOOR_WIDTH) / 2, 0, 0]} rotation={[0, -side * DOOR_SWING, 0]}>
            <mesh position={[(-side * leafWidth) / 2, DOOR_HEIGHT / 2, 0]}>
              <boxGeometry args={[leafWidth, DOOR_HEIGHT - 0.04, 0.04]} />
              <meshStandardMaterial
                color={frosted ? PALETTE.frosted : PALETTE.glass}
                transparent
                opacity={frosted ? 0.8 : 0.22}
                depthWrite={false}
              />
            </mesh>
            <mesh position={[-side * (leafWidth - 0.12), DOOR_HEIGHT / 2, 0.05]}>
              <boxGeometry args={[0.04, 0.6, 0.04]} />
              <meshStandardMaterial color={PALETTE.aluminium} metalness={0.7} roughness={0.3} />
            </mesh>
          </group>
        </group>
      ))}
      <mesh position={[0, (DOOR_HEIGHT + PARTITION_HEIGHT) / 2, 0]} castShadow>
        <boxGeometry args={[DOOR_WIDTH, PARTITION_HEIGHT - DOOR_HEIGHT, 0.1]} />
        <meshStandardMaterial color={PALETTE.aluminium} metalness={0.5} roughness={0.4} />
      </mesh>
    </group>
  );
};
