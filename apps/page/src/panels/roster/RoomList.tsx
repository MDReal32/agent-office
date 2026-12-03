import type { RosterRoom } from "@agent-office/api";

import { formatRoomName } from "../../scene/format-room-name";
import { BUTTON_CLASS } from "./const";

interface RoomListProps {
  rooms: RosterRoom[];
  onAdd: () => void;
  onDraftAgent: (room: RosterRoom) => void;
  onEdit: (room: RosterRoom) => void;
  onRemove: (room: RosterRoom) => void;
}

export const RoomList = ({ rooms, onAdd, onDraftAgent, onEdit, onRemove }: RoomListProps) => (
  <section className="flex flex-col gap-2">
    <div className="flex items-center justify-between">
      <h3 className="text-xs font-medium text-neutral-500 uppercase">Rooms</h3>
      <button type="button" onClick={onAdd} className={BUTTON_CLASS}>
        Add room
      </button>
    </div>
    {rooms.length === 0 && <p className="text-sm text-neutral-500">No rooms yet.</p>}
    <ul className="flex flex-col gap-1">
      {rooms.map(room => (
        <li key={room.id} className="flex items-center justify-between gap-2 rounded-lg bg-white/5 px-2 py-1.5">
          <div className="min-w-0">
            <p className="text-sm text-neutral-100">{formatRoomName(room.id)}</p>
            <p className="truncate text-xs text-neutral-400">
              {room.departments.length > 0 ? room.departments.join(", ") : "No departments"}
            </p>
          </div>
          <div className="flex shrink-0 gap-1">
            <button
              type="button"
              onClick={() => onDraftAgent(room)}
              title="Have Claude draft a new agent for this room"
              className={`${BUTTON_CLASS} text-sky-300`}
            >
              AI agent
            </button>
            <button type="button" onClick={() => onEdit(room)} className={BUTTON_CLASS}>
              Edit
            </button>
            <button type="button" onClick={() => onRemove(room)} className={BUTTON_CLASS}>
              Remove
            </button>
          </div>
        </li>
      ))}
    </ul>
  </section>
);
