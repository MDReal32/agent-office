import { useContext, useEffect, useState } from "react";

import { ChatImageLoaderContext } from "./chat-image-loader-context";

export const useChatImageUrl = (imageId: string) => {
  const load = useContext(ChatImageLoaderContext);
  const [url, setUrl] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    if (!load) {
      setFailed(true);
      return;
    }

    let current = true;
    setUrl(null);
    setFailed(false);
    load(imageId).then(
      loaded => current && setUrl(loaded),
      () => current && setFailed(true)
    );

    return () => {
      current = false;
    };
  }, [load, imageId]);

  return { url, failed };
};
