interface DeskScreenProps {
  color: string;
  working: boolean;
}

/**
 * What the monitor of a desk shows: it glows in the occupant's status colour, brighter while they work.
 */
export const DeskScreen = ({ color, working }: DeskScreenProps) => (
  <mesh position={[0, 1.12, -0.21]}>
    <planeGeometry args={[0.87, 0.47]} />
    <meshStandardMaterial color={color} emissive={color} emissiveIntensity={working ? 1.4 : 0.45} />
  </mesh>
);
