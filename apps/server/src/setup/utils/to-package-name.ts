/**
 * A folder's name as an npm package name: lowercase, with what npm doesn't allow turned into hyphens.
 */
export const toPackageName = (folderName: string) =>
  folderName
    .toLowerCase()
    .replace(/[^a-z0-9._-]+/g, "-")
    .replace(/^[._-]+/, "") || "workspace";
