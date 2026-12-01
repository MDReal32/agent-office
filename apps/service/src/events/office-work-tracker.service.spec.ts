import { OFFICE_EVENT } from "@example-org/office-api";
import { describe, expect, it, vi } from "vitest";

import { OfficeEventBus } from "./office-event-bus.service";
import { OfficeWorkTracker } from "./office-work-tracker.service";

const setUp = () => {
  const events = new OfficeEventBus();
  const tracker = new OfficeWorkTracker(events);
  const startWork = (actorId: string) =>
    events.publish({ type: OFFICE_EVENT.workStarted, actorId, taskId: "task", assignment: "Do it" });

  return { events, tracker, startWork };
};

describe("OfficeWorkTracker", () => {
  it("marks an actor working once its work starts", () => {
    const { tracker, startWork } = setUp();

    startWork("programming-backend");

    expect(tracker.isWorking("programming-backend")).toBe(true);
    expect(tracker.busyActors("hr-policy")).toEqual(["programming-backend"]);
  });

  it("marks an actor working when it uses a tool", () => {
    const { events, tracker } = setUp();

    events.publish({ type: OFFICE_EVENT.workTool, actorId: "qa-e2e", tool: "Bash" });

    expect(tracker.isWorking("qa-e2e")).toBe(true);
  });

  it("marks an actor idle when its work finishes", () => {
    const { events, tracker, startWork } = setUp();
    startWork("qa-e2e");

    events.publish({
      type: OFFICE_EVENT.workFinished,
      actorId: "qa-e2e",
      taskId: "task",
      status: "completed",
      summary: "",
      usage: null,
      sessionId: null
    });

    expect(tracker.isWorking("qa-e2e")).toBe(false);
    expect(tracker.busyActors("hr-policy")).toEqual([]);
  });

  it("marks an actor idle when its turn finishes", () => {
    const { events, tracker, startWork } = setUp();
    startWork("qa-e2e");

    events.publish({ type: OFFICE_EVENT.turnFinished, actorId: "qa-e2e", costUsd: 0.1, isError: false });

    expect(tracker.isWorking("qa-e2e")).toBe(false);
  });

  it("leaves the given actor out of the busy ones", () => {
    const { tracker, startWork } = setUp();
    startWork("hr-policy");
    startWork("qa-e2e");

    expect(tracker.busyActors("hr-policy")).toEqual(["qa-e2e"]);
  });

  it("notifies on every change, and not when nothing changed", () => {
    const { events, tracker, startWork } = setUp();
    const notified = vi.fn();
    tracker.changes().subscribe(notified);

    startWork("qa-e2e");
    events.publish({ type: OFFICE_EVENT.workTool, actorId: "qa-e2e", tool: "Read" });
    events.publish({ type: OFFICE_EVENT.turnFinished, actorId: "qa-e2e", costUsd: 0, isError: false });
    events.publish({ type: OFFICE_EVENT.turnFinished, actorId: "qa-e2e", costUsd: 0, isError: false });

    expect(notified).toHaveBeenCalledTimes(2);
  });

  it("stops following the office once it is shut down", () => {
    const { tracker, startWork } = setUp();

    tracker.onModuleDestroy();
    startWork("qa-e2e");

    expect(tracker.isWorking("qa-e2e")).toBe(false);
  });
});
