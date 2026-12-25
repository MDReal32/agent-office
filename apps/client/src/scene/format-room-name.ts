import { WORD_NAME } from "./const";

/**
 * Turns a room id such as `cyber-security` into the name its sign shows, `Cyber security`, or `pm` into
 * `PM`.
 */
export const formatRoomName = (roomId: string) => {
  const words = roomId
    .split("-")
    .map(word => WORD_NAME.get(word) ?? word)
    .join(" ");

  return words.charAt(0).toUpperCase() + words.slice(1);
};
