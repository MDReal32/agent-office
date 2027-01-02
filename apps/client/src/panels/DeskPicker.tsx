import type { OfficeState } from "../office-state/types/office-state";
import { formatPersonName } from "../scene/format-person-name";
import { formatRoomName } from "../scene/format-room-name";
import { FLOATING_CARD_CLASS } from "./const";

interface DeskPickerProps {
  office: OfficeState;
  selectedId: string | null;
  onSelect: (occupantId: string | null) => void;
}

/**
 * Picks a desk from the keyboard, which can't reach the ones drawn in the 3D office. It shows only
 * while the keyboard is on it, over the page, so nothing moves under the mouse when it goes.
 */
export const DeskPicker = ({ office, selectedId, onSelect }: DeskPickerProps) => {
  const occupants = [...office.desks.values()].map(({ occupant }) => occupant);

  return (
    <select
      aria-label="Desk to look at"
      value={selectedId ?? ""}
      onChange={event => onSelect(event.target.value || null)}
      className={`${FLOATING_CARD_CLASS} sr-only rounded-xl text-sm text-neutral-100 focus:not-sr-only focus:absolute focus:top-full focus:left-0 focus:z-10 focus:mt-3 focus:max-w-72 focus:px-3 focus:py-2`}
    >
      <option value="">Choose a desk</option>
      {office.rooms.map(room => (
        <optgroup key={room.id} label={formatRoomName(room.id)}>
          {occupants
            .filter(({ roomId }) => roomId === room.id)
            .map(occupant => (
              <option key={occupant.id} value={occupant.id}>
                {formatPersonName(occupant)}
              </option>
            ))}
        </optgroup>
      ))}
    </select>
  );
};
