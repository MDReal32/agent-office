import { useThree } from "@react-three/fiber";
import { type ReactNode, useLayoutEffect, useRef } from "react";
import type { Group } from "three";

import { mergeMeshes } from "./merge-meshes";

interface MergedMeshesProps {
  children: ReactNode;
}

/**
 * What stands still beside each other, drawn in a few strokes instead of one for each part, which is what a
 * phone is slow at. It looks the same. Whoever renders it does so only when something in it changes, since that
 * merges it and draws the shadows anew.
 */
export const MergedMeshes = ({ children }: MergedMeshesProps) => {
  const group = useRef<Group>(null);
  const gl = useThree(state => state.gl);
  const invalidate = useThree(state => state.invalidate);

  useLayoutEffect(() => {
    if (!group.current) {
      return;
    }
    const refresh = () => {
      gl.shadowMap.needsUpdate = true;
      invalidate();
    };
    const split = mergeMeshes(group.current);
    refresh();

    return () => {
      split();
      refresh();
    };
  });

  return <group ref={group}>{children}</group>;
};
