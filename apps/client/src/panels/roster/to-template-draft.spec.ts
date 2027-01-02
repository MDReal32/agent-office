import { describe, expect, it } from "vitest";

import { NEW_AGENT } from "./const";
import { toTemplateDraft } from "./to-template-draft";

const template = { ...NEW_AGENT, id: "copywriter", department: "marketing" };

describe("toTemplateDraft", () => {
  it("seats a template in the room that holds its department", () => {
    const rooms = [{ id: "growth", departments: ["sales", "marketing"] }];

    expect(toTemplateDraft(template, rooms)).toEqual({ roomId: "growth", agent: template });
  });

  it("gives a department no room holds a room of its own", () => {
    expect(toTemplateDraft(template, []).roomId).toBe("marketing");
  });

  it("leaves a template without a department in the lobby", () => {
    expect(toTemplateDraft({ ...template, department: null }, []).roomId).toBeNull();
  });
});
