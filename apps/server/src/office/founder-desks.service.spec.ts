import { OFFICE_EVENT, type OfficeEvent } from "@agent-office/api";
import { NEVER } from "rxjs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { FloorPlanService } from "../floor-plan/floor-plan.service";
import { buildFloorPlan } from "../floor-plan/utils/build-floor-plan";
import { FOUNDER_AWAY_GRACE_MS } from "./const";
import { FounderDesksService } from "./founder-desks.service";

const startService = () => {
  const floorPlan = new FloorPlanService();
  floorPlan.furnish(buildFloorPlan({ rooms: {} }, { id: "pm-coordinator", department: "pm", person: null }, []));
  const events = new OfficeEventBus();
  const published: OfficeEvent[] = [];
  events.stream().subscribe(event => published.push(event));

  return { floorPlan, published, service: new FounderDesksService(floorPlan, events) };
};

const presence = (published: OfficeEvent[]) =>
  published.flatMap(event => (event.type === OFFICE_EVENT.presenceChanged ? [[event.actorId, event.present]] : []));

describe("FounderDesksService", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("sits a founder back at their desk while their page is open, and empties it a while after", () => {
    const { floorPlan, published, service } = startService();
    service.attend("founder-octocat", NEVER).subscribe().unsubscribe();
    vi.advanceTimersByTime(FOUNDER_AWAY_GRACE_MS);
    published.length = 0;

    const page = service.attend("founder-octocat", NEVER).subscribe();
    expect(floorPlan.current().present).toEqual(["founder-octocat"]);
    expect(published.some(event => event.type === OFFICE_EVENT.occupantArrived)).toBe(false);

    page.unsubscribe();
    expect(floorPlan.current().present).toEqual(["founder-octocat"]);
    vi.advanceTimersByTime(FOUNDER_AWAY_GRACE_MS);
    expect(floorPlan.current().present).toEqual([]);
    expect(floorPlan.current().occupants.map(({ id }) => id)).toContain("founder-octocat");
    expect(presence(published)).toEqual([
      ["founder-octocat", true],
      ["founder-octocat", false]
    ]);
  });

  it("gives a GitHub member a desk the first time they enter, and keeps it when they leave", () => {
    const { floorPlan, published, service } = startService();

    service.attend("founder-octocat", NEVER).subscribe().unsubscribe();
    vi.advanceTimersByTime(FOUNDER_AWAY_GRACE_MS);

    expect(published[0]).toMatchObject({ type: OFFICE_EVENT.occupantArrived, occupant: { id: "founder-octocat" } });
    expect(floorPlan.current().occupants.map(({ id }) => id)).toContain("founder-octocat");
    expect(floorPlan.current().present).toEqual([]);
  });

  it("keeps a founder present while another of their pages is open, and through a reload", () => {
    const { floorPlan, published, service } = startService();

    const first = service.attend("founder-octocat", NEVER).subscribe();
    const second = service.attend("founder-octocat", NEVER).subscribe();
    first.unsubscribe();
    vi.advanceTimersByTime(FOUNDER_AWAY_GRACE_MS);
    expect(floorPlan.current().present).toEqual(["founder-octocat"]);

    second.unsubscribe();
    vi.advanceTimersByTime(FOUNDER_AWAY_GRACE_MS / 2);
    service.attend("founder-octocat", NEVER).subscribe();
    vi.advanceTimersByTime(FOUNDER_AWAY_GRACE_MS);

    expect(floorPlan.current().present).toEqual(["founder-octocat"]);
    expect(presence(published)).toEqual([["founder-octocat", true]]);
  });
});
