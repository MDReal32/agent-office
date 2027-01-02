import { fetchChatImage } from "../../connection/fetch-chat-image";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import type { ChatImageLoader } from "./types/chat-image-loader";

/**
 * A loader that fetches each image once for the page's life, since an image's id is the hash of its
 * bytes. A failed fetch is forgotten, so the next bubble that shows the image tries again.
 */
export const createChatImageLoader = (keeper: OfficeSessionKeeper): ChatImageLoader => {
  const loaded = new Map<string, Promise<string>>();

  return imageId => {
    const known = loaded.get(imageId);
    if (known) {
      return known;
    }

    const loading = fetchChatImage(keeper, imageId).then(blob => URL.createObjectURL(blob));
    loaded.set(imageId, loading);
    loading.catch(() => loaded.delete(imageId));
    return loading;
  };
};
