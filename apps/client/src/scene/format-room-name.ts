import { ROOM_NAME } from "./const";

/**
 * Turns a room id such as `cyber-security` into the name its sign shows, `Cyber security`, or `pm` into
 * `PM`.
 */
export const formatRoomName = (roomId: string) => {
  const named = ROOM_NAME.get(roomId);
  if (named) {
    return named;
  }

  const words = roomId.replaceAll("-", " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
};
