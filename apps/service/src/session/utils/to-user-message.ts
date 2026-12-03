import type { SDKUserMessage } from "@anthropic-ai/claude-agent-sdk";
import type { MessageImage } from "@example-org/office-api";

import { toImageBlock } from "./to-image-block";

/**
 * The prompt as Claude Code takes it: plain text, or the images first and the text after them, which
 * is the order Claude reads images best in.
 */
export const toUserMessage = (text: string, images: MessageImage[] = []) =>
  ({
    type: "user",
    message: {
      role: "user",
      content:
        images.length === 0 ? text : [...images.map(toImageBlock), ...(text ? [{ type: "text" as const, text }] : [])]
    },
    parent_tool_use_id: null
  }) satisfies SDKUserMessage;
