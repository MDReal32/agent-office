import { MAX_IMAGE_DATA_LENGTH, MAX_PROMPT_IMAGES, PROMPT_IMAGE_MEDIA_TYPES } from "./const.mjs";

/**
 * The images a prompt's transcript entry carries as base64, in the shape the office takes, leaving
 * out any of a type or size it does not keep.
 */
export const imagesOfEntry = entry => {
  const content = entry.message?.content;
  if (!Array.isArray(content)) {
    return [];
  }

  return content
    .filter(
      ({ type, source }) =>
        type === "image" &&
        source?.type === "base64" &&
        PROMPT_IMAGE_MEDIA_TYPES.includes(source.media_type) &&
        typeof source.data === "string" &&
        source.data.length <= MAX_IMAGE_DATA_LENGTH
    )
    .slice(0, MAX_PROMPT_IMAGES)
    .map(({ source }) => ({ mediaType: source.media_type, data: source.data }));
};
