import type { Gender, PersonLook } from "@agent-office/api";
import { memo } from "react";

import { MergedMeshes } from "../merge/MergedMeshes";
import { AvatarBody } from "./AvatarBody";
import { AvatarFace } from "./AvatarFace";
import { AvatarHair } from "./AvatarHair";
import { HEAD_CENTER, HEAD_RADIUS } from "./const";

interface AvatarShapeProps {
  look: PersonLook;
  gender: Gender | null;
}

/**
 * A person from head to toe, who moves as one.
 */
export const AvatarShape = memo(({ look, gender }: AvatarShapeProps) => (
  <MergedMeshes>
    <AvatarBody look={look} gender={gender} />
    <mesh position={HEAD_CENTER} castShadow>
      <sphereGeometry args={[HEAD_RADIUS, 24, 20]} />
      <meshStandardMaterial color={look.skin} />
    </mesh>
    <AvatarFace look={look} />
    <AvatarHair look={look} />
  </MergedMeshes>
));
