/**
 * Turns a room id such as `cyber-security` into the name its sign shows, `Cyber security`.
 */
export const formatRoomName = (roomId: string) => {
  const words = roomId.replaceAll("-", " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
};
