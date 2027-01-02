import { ChatImage } from "./ChatImage";

interface ChatImagesProps {
  imageIds: string[];
}

export const ChatImages = ({ imageIds }: ChatImagesProps) => (
  <div className="flex flex-wrap gap-1.5">
    {imageIds.map(imageId => (
      <ChatImage key={imageId} imageId={imageId} />
    ))}
  </div>
);
