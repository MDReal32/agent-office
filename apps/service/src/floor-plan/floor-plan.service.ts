import type { FloorPlan, Occupant } from "@agent-office/api";
import { Injectable } from "@nestjs/common";

import { FOUNDERS_ROOM, LOBBY_ROOM } from "./const";
import { FloorPlanNotReadyException } from "./exceptions/floor-plan-not-ready.exception";
import type { Seating } from "./types/seating";

@Injectable()
export class FloorPlanService {
  private plan: FloorPlan | null = null;
  private furnishedIds = new Set<string>();

  furnish(plan: FloorPlan) {
    this.plan = plan;
    this.furnishedIds = new Set(plan.occupants.map(({ id }) => id));
  }

  /**
   * Swaps in the workspace's rooms and agents as they are now, keeping everyone the office seated
   * since, such as the founders and the sessions outside the office, and who is present.
   */
  refurnish(plan: FloorPlan) {
    const current = this.current();
    const planIds = new Set(plan.occupants.map(({ id }) => id));
    const seatedSince = current.occupants.filter(({ id }) => !this.furnishedIds.has(id) && !planIds.has(id));

    this.furnish({ ...plan, occupants: [...plan.occupants, ...seatedSince], present: current.present });
    this.furnishedIds = planIds;
  }

  current() {
    if (!this.plan) {
      throw new FloorPlanNotReadyException();
    }

    return this.plan;
  }

  /**
   * An agent the roster did not list, such as one a plugin added mid-session, is given a desk in the
   * lobby instead of being dropped, so every agent that works is seen working.
   */
  seat(agentName: string): Seating {
    const plan = this.current();
    const seated = plan.occupants.find(occupant => occupant.id === agentName);
    if (seated) {
      return { occupant: seated, arrived: false };
    }

    return this.seatNew({ id: agentName, kind: "agent", roomId: LOBBY_ROOM.id, department: null, person: null });
  }

  /**
   * A Claude Code session outside the office is the founders' assistant at work, so it gets a desk of
   * its own in the coordinator's room, played by the assistant's person.
   */
  seatSession(deskId: string): Seating {
    const plan = this.current();
    const seated = plan.occupants.find(occupant => occupant.id === deskId);
    if (seated) {
      return { occupant: seated, arrived: false };
    }

    const coordinator = plan.occupants.find(occupant => occupant.id === plan.coordinator);
    return this.seatNew({
      id: deskId,
      kind: "agent",
      roomId: coordinator?.roomId ?? LOBBY_ROOM.id,
      department: null,
      person: plan.assistant
    });
  }

  /**
   * A founder signed in to the office gets a desk of their own in the founders' room the first time
   * they enter it, and keeps it until the office service restarts, empty while they are away.
   */
  seatFounder(deskId: string): Seating {
    const seated = this.current().occupants.find(occupant => occupant.id === deskId);
    if (seated) {
      return { occupant: seated, arrived: false };
    }

    return this.seatNew({ id: deskId, kind: "person", roomId: FOUNDERS_ROOM.id, department: null, person: null });
  }

  setPresent(deskId: string, present: boolean) {
    const plan = this.current();
    const others = plan.present.filter(id => id !== deskId);
    this.plan = { ...plan, present: present ? [...others, deskId] : others };
  }

  private seatNew(occupant: Occupant): Seating {
    const plan = this.current();
    this.plan = { ...plan, occupants: [...plan.occupants, occupant] };

    return { occupant, arrived: true };
  }
}
