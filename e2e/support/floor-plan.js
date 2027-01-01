/** The rooms and agents a page shows now: the last floor plan the office sent it. */
export const readFloorPlan = chat =>
  chat.events.filter(event => event.type === "floor-plan.changed").at(-1)?.floorPlan ?? null;

/** Waits until the floor plan a page shows passes `check`, and answers it. */
export const waitForFloorPlan = (chat, check) =>
  chat.waitFor(() => {
    const plan = readFloorPlan(chat);

    return plan && check(plan) ? plan : null;
  });

/** The rooms of a floor plan by their ids, and the agents in them, each sorted. */
export const listRooms = plan => plan.rooms.map(room => room.id).sort();

export const listAgents = plan =>
  plan.occupants
    .filter(occupant => occupant.kind === "agent")
    .map(occupant => occupant.id)
    .sort();

/** Whether a floor plan still has a room or an agent of the home's repository `name`. */
export const showsRepository = (plan, name) =>
  plan.rooms.some(room => room.id.startsWith(`${name}:`)) ||
  plan.occupants.some(occupant => occupant.repository === name || occupant.id.startsWith(`${name}-`));

/** How many events of a `type` a page got. */
export const countEvents = (chat, type) => chat.events.filter(event => event.type === type).length;
