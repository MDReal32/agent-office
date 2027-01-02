import { useChatImageUrl } from "./use-chat-image-url";

interface ChatImageProps {
  imageId: string;
}

export const ChatImage = ({ imageId }: ChatImageProps) => {
  const { url, failed } = useChatImageUrl(imageId);

  if (failed) {
    return <span className="rounded-lg bg-white/5 px-3 py-2 text-xs text-neutral-500">The image can't be shown.</span>;
  }
  if (!url) {
    return <span role="img" aria-label="Loading" className="block size-24 animate-pulse rounded-lg bg-white/5" />;
  }

  return (
    <a href={url} target="_blank" rel="noreferrer" className="block overflow-hidden rounded-lg">
      <img src={url} alt="Sent in the chat" className="max-h-48 max-w-full object-contain" />
    </a>
  );
};
