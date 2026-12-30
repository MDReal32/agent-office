import { REPOSITORY_SEPARATOR } from "@agent-office/api";

/**
 * Splits an id at the repository it starts with, so `shop:reviewer` is `shop` and `reviewer`. The
 * repository is null for what is the office's own.
 */
export const splitRepositoryId = (id: string) => {
  const separatorAt = id.indexOf(REPOSITORY_SEPARATOR);
  if (separatorAt === -1) {
    return { repository: null, ownId: id };
  }

  return { repository: id.slice(0, separatorAt), ownId: id.slice(separatorAt + REPOSITORY_SEPARATOR.length) };
};
