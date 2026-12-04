import { CloseIcon } from "../CloseIcon";
import type { AttachedImage } from "./types/attached-image";

interface AttachedImagesProps {
  images: AttachedImage[];
  onRemove: (key: string) => void;
}

/**
 * The images waiting to go with the next message, each with a button to take it off.
 */
export const AttachedImages = ({ images, onRemove }: AttachedImagesProps) => (
  <ul aria-label="Images to send" className="flex flex-wrap gap-2 px-4 pt-3">
    {images.map(({ key, previewUrl }, index) => (
      <li key={key} className="relative">
        <img src={previewUrl} alt={`Attachment ${index + 1}`} className="size-16 rounded-lg object-cover" />
        <button
          type="button"
          aria-label={`Remove attachment ${index + 1}`}
          onClick={() => onRemove(key)}
          className="absolute -top-1.5 -right-1.5 flex size-5 items-center justify-center rounded-full bg-neutral-700 text-neutral-200 ring-2 ring-neutral-900 hover:bg-neutral-600"
        >
          <CloseIcon />
        </button>
      </li>
    ))}
  </ul>
);
