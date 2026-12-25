import { ROSTER_ID_MAX_LENGTH, ROSTER_ID_PATTERN, type RosterRoom } from "@agent-office/api";

import { formatRoomName } from "../../scene/format-room-name";
import { FIELD_CLASS, LABEL_CLASS } from "../form/const";
import { ROSTER_ID_FORMAT } from "./const";
import { findRoomOfDepartment } from "./find-room-of-department";
import { listDepartments } from "./list-departments";

interface AgentPlacementFieldsProps {
  rooms: RosterRoom[];
  roomId: string;
  department: string;
  moved: boolean;
  onChange: (roomId: string, department: string) => void;
}

/**
 * The room and department, each picked from the office's or typed in new. A department another room
 * holds brings its room along. `moved` says the form changed them: only then does a save write the rooms.
 */
export const AgentPlacementFields = ({ rooms, roomId, department, moved, onChange }: AgentPlacementFieldsProps) => {
  const room = rooms.find(({ id }) => id === roomId);
  const holder = department === "" ? null : findRoomOfDepartment(rooms, department);

  const changeDepartment = (value: string) => {
    const next = value.trim();
    onChange(findRoomOfDepartment(rooms, next)?.id ?? roomId, next);
  };

  return (
    <div className="grid grid-cols-2 gap-2">
      <label className={LABEL_CLASS}>
        Room
        <input
          value={roomId}
          onChange={event => onChange(event.target.value.trim(), department)}
          list="roster-rooms"
          pattern={ROSTER_ID_PATTERN.source}
          title={ROSTER_ID_FORMAT}
          maxLength={ROSTER_ID_MAX_LENGTH}
          placeholder="none: the lobby"
          className={FIELD_CLASS}
        />
        <datalist id="roster-rooms">
          {rooms.map(({ id }) => (
            <option key={id} value={id}>
              {formatRoomName(id)}
            </option>
          ))}
        </datalist>
        {moved && roomId !== "" && !room && <span className="text-sky-300">New room, created on save.</span>}
      </label>
      <label className={LABEL_CLASS}>
        Department
        <input
          value={department}
          onChange={event => changeDepartment(event.target.value)}
          list="roster-departments"
          pattern={ROSTER_ID_PATTERN.source}
          title={ROSTER_ID_FORMAT}
          maxLength={ROSTER_ID_MAX_LENGTH}
          placeholder="none: the lobby"
          className={FIELD_CLASS}
        />
        <datalist id="roster-departments">
          {(room?.departments ?? listDepartments(rooms)).map(name => (
            <option key={name} value={name} />
          ))}
        </datalist>
        {moved && department !== "" && roomId !== "" && !holder && (
          <span className="text-sky-300">New department, added on save.</span>
        )}
      </label>
    </div>
  );
};
