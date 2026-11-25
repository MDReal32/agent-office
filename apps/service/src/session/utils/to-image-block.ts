import type { MessageImage } from "@example-org/office-api";

export const toImageBlock = ({ mediaType, data }: MessageImage) => ({
  type: "image" as const,
  source: { type: "base64" as const, media_type: mediaType, data }
});
