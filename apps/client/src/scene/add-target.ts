/**
 * Writes a target after a role's name in brackets, with the target's hyphens as spaces:
 * `assistant` and `admin-panel` give `assistant (admin panel)`. A role without a target is as it was.
 */
export const addTarget = (name: string, target: string | null) =>
  target === null ? name : `${name} (${target.replaceAll("-", " ")})`;
