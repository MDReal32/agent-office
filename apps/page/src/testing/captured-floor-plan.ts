import type { FloorPlan } from "@example-org/office-api";

export const CAPTURED_FLOOR_PLAN: FloorPlan = {
  rooms: [
    {
      id: "architect",
      kind: "department"
    },
    {
      id: "ba",
      kind: "department"
    },
    {
      id: "cyber-security",
      kind: "department"
    },
    {
      id: "devops",
      kind: "department"
    },
    {
      id: "docs",
      kind: "department"
    },
    {
      id: "pm",
      kind: "department"
    },
    {
      id: "po",
      kind: "department"
    },
    {
      id: "programming",
      kind: "department"
    },
    {
      id: "qa",
      kind: "department"
    },
    {
      id: "founders",
      kind: "founders"
    },
    {
      id: "lobby",
      kind: "lobby"
    }
  ],
  occupants: [
    {
      id: "pm-coordinator",
      kind: "agent",
      roomId: "pm"
    },
    {
      id: "founder",
      kind: "person",
      roomId: "founders"
    },
    {
      id: "architect-gate",
      kind: "agent",
      roomId: "architect"
    },
    {
      id: "architect-reviewer",
      kind: "agent",
      roomId: "architect"
    },
    {
      id: "ba-assistant",
      kind: "agent",
      roomId: "ba"
    },
    {
      id: "claude",
      kind: "agent",
      roomId: "lobby"
    },
    {
      id: "cyber-security-reviewer",
      kind: "agent",
      roomId: "cyber-security"
    },
    {
      id: "devops-engineer",
      kind: "agent",
      roomId: "devops"
    },
    {
      id: "docs-writer",
      kind: "agent",
      roomId: "docs"
    },
    {
      id: "Explore",
      kind: "agent",
      roomId: "lobby"
    },
    {
      id: "general-purpose",
      kind: "agent",
      roomId: "lobby"
    },
    {
      id: "Plan",
      kind: "agent",
      roomId: "lobby"
    },
    {
      id: "po-proxy",
      kind: "agent",
      roomId: "po"
    },
    {
      id: "programming-backend",
      kind: "agent",
      roomId: "programming"
    },
    {
      id: "programming-database",
      kind: "agent",
      roomId: "programming"
    },
    {
      id: "programming-frontend",
      kind: "agent",
      roomId: "programming"
    },
    {
      id: "programming-infra",
      kind: "agent",
      roomId: "programming"
    },
    {
      id: "qa-browser",
      kind: "agent",
      roomId: "qa"
    },
    {
      id: "qa-e2e",
      kind: "agent",
      roomId: "qa"
    },
    {
      id: "statusline-setup",
      kind: "agent",
      roomId: "lobby"
    },
    {
      id: "web-fetch",
      kind: "agent",
      roomId: "lobby"
    }
  ]
};
