/**
 * Gives an image of the chat as a URL an `<img>` can show, fetched once with the admin's sign-in.
 */
export type ChatImageLoader = (imageId: string) => Promise<string>;
