/**
 * The first letters of a name's first two words, such as `PC` for `PM coordinator`.
 */
export const formatInitials = (name: string) =>
  name
    .split(" ")
    .slice(0, 2)
    .map(word => word.charAt(0).toUpperCase())
    .join("");
