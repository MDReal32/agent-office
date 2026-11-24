import type { FloorPlan, Occupant, Person } from "@example-org/office-api";
import { Injectable } from "@nestjs/common";

import { LOBBY_ROOM, MANAGEMENT_ROOM } from "./const";
import { FloorPlanNotReadyException } from "./exceptions/floor-plan-not-ready.exception";
import type { Seating } from "./types/seating";

@Injectable()
export class FloorPlanService {
  private plan: FloorPlan | null = null;
  private assistant: Person | null = null;

  /**
   * `assistant` is the person every Claude Code session outside the office is drawn as.
   */
  furnish(plan: FloorPlan, assistant: Person | null = null) {
    this.plan = plan;
    this.assistant = assistant;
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
   * its own in the management room, played by the assistant's person.
   */
  seatSession(deskId: string): Seating {
    const seated = this.current().occupants.find(occupant => occupant.id === deskId);
    if (seated) {
      return { occupant: seated, arrived: false };
    }

    return this.seatNew({
      id: deskId,
      kind: "agent",
      roomId: MANAGEMENT_ROOM.id,
      department: null,
      person: this.assistant
    });
  }

  private seatNew(occupant: Occupant): Seating {
    const plan = this.current();
    this.plan = { ...plan, occupants: [...plan.occupants, occupant] };

    return { occupant, arrived: true };
  }
}
