import { createContext } from "react";

import type { ChatImageLoader } from "./types/chat-image-loader";

export const ChatImageLoaderContext = createContext<ChatImageLoader | null>(null);
