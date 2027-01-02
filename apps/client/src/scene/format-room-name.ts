import { REPOSITORY_ROOM_ID, WORD_NAME } from "./const";
import { splitRepositoryId } from "./split-repository-id";

/**
 * Turns a room id such as `cyber-security` into the name its sign shows, `Cyber security`, or `pm` into
 * `PM`. A room of a home's repository names the repository first, `Shop: Engineering`, and the room its
 * agents share goes by the repository alone.
 */
export const formatRoomName = (roomId: string): string => {
  const { repository, ownId } = splitRepositoryId(roomId);
  if (repository) {
    const name = formatRoomName(repository);

    return ownId === REPOSITORY_ROOM_ID ? name : `${name}: ${formatRoomName(ownId)}`;
  }

  const words = roomId
    .split("-")
    .map(word => WORD_NAME.get(word) ?? word)
    .join(" ");

  return words.charAt(0).toUpperCase() + words.slice(1);
};
