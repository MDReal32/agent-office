/**
 * The longest side an image keeps when sent: Claude scales anything larger down to about this before
 * reading it, so a larger image only costs upload time.
 */
export const MAX_IMAGE_EDGE_PX = 1568;

/**
 * What an image is turned into when it has to be made smaller or is of a type Claude can't read.
 */
export const RESIZED_IMAGE_TYPE = "image/webp";

export const RESIZED_IMAGE_QUALITY = 0.9;
