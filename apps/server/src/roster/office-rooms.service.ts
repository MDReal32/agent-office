import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { RosterRoom } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";
import { type Document, isMap, isScalar, parseDocument } from "yaml";

import { FloorPlanLoaderService } from "../floor-plan/floor-plan-loader.service";
import { OFFICE_CONFIG_FILE, WORKSPACE_ROOT } from "../workspace/const";
import { loadOfficeConfig } from "../workspace/utils/load-office-config";
import { RESERVED_ROOM_IDS } from "./const";
import { DepartmentTakenException } from "./exceptions/department-taken.exception";
import { RoomExistsException } from "./exceptions/room-exists.exception";
import { RoomIdReservedException } from "./exceptions/room-id-reserved.exception";
import { RoomNotFoundException } from "./exceptions/room-not-found.exception";

const ROOMS_KEY = "rooms";

/**
 * Adds, changes and removes the rooms in the workspace's `office.yml`, keeping the rest of the file,
 * its comments included, as it was, and shows each change on the floor plan at once.
 */
@Injectable()
export class OfficeRoomsService {
  private readonly configFile: string;

  constructor(
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    private readonly floorPlanLoader: FloorPlanLoaderService
  ) {
    this.configFile = join(workspaceRoot, OFFICE_CONFIG_FILE);
  }

  list() {
    return Object.entries(loadOfficeConfig(this.workspaceRoot).rooms).map(
      ([id, departments]) => ({ id, departments }) satisfies RosterRoom
    );
  }

  create(room: RosterRoom) {
    this.checkRoom(room, null);

    this.edit(document => document.setIn([ROOMS_KEY, room.id], this.departmentsNode(document, room)));
    return room;
  }

  update(roomId: string, room: RosterRoom) {
    this.checkRoom(room, roomId);

    this.edit(document => {
      const pair = this.roomsMap(document)?.items.find(item => isScalar(item.key) && item.key.value === roomId);
      if (!pair) {
        throw new RoomNotFoundException(roomId);
      }
      pair.key = document.createNode(room.id);
      pair.value = this.departmentsNode(document, room);
    });
    return room;
  }

  remove(roomId: string) {
    this.edit(document => {
      if (!document.deleteIn([ROOMS_KEY, roomId])) {
        throw new RoomNotFoundException(roomId);
      }
    });
  }

  private checkRoom(room: RosterRoom, replacedRoomId: string | null) {
    if (RESERVED_ROOM_IDS.includes(room.id)) {
      throw new RoomIdReservedException(room.id);
    }

    const others = this.list().filter(({ id }) => id !== replacedRoomId);
    if (others.some(({ id }) => id === room.id)) {
      throw new RoomExistsException(room.id);
    }
    for (const department of room.departments) {
      const holder = others.find(({ departments }) => departments.includes(department));
      if (holder) {
        throw new DepartmentTakenException(department, holder.id);
      }
    }
  }

  private departmentsNode(document: Document, { departments }: RosterRoom) {
    const node = document.createNode(departments);
    node.flow = true;

    return node;
  }

  private roomsMap(document: Document) {
    const rooms = document.get(ROOMS_KEY);

    return isMap(rooms) ? rooms : null;
  }

  private edit(change: (document: Document) => void) {
    const document = parseDocument(readFileSync(this.configFile, "utf8"));
    change(document);

    writeFileSync(this.configFile, document.toString({ flowCollectionPadding: false }));
    this.floorPlanLoader.reload();
  }
}
