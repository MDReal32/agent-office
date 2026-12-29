import { GearIcon } from "./GearIcon";
import { IconButton } from "./IconButton";
import { SignOutIcon } from "./SignOutIcon";

interface CornerButtonsProps {
  onOpenSettings: () => void;
  onLeave: () => void;
}

/**
 * What is seldom needed, in the corner at the bottom left: beside the chat, or above it where the screen
 * has no room for both.
 */
export const CornerButtons = ({ onOpenSettings, onLeave }: CornerButtonsProps) => (
  <div className="flex gap-2">
    <IconButton name="Settings" icon={<GearIcon />} onClick={onOpenSettings} />
    <IconButton name="Sign out" icon={<SignOutIcon />} onClick={onLeave} />
  </div>
);
