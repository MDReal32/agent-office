import type { FloorPlan } from "@example-org/office-api";

export const CAPTURED_FLOOR_PLAN: FloorPlan = {
  rooms: [
    {
      id: "architect",
      kind: "department"
    },
    {
      id: "management",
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
      roomId: "management",
      department: "pm"
    },
    {
      id: "founder",
      kind: "person",
      roomId: "founders",
      department: null
    },
    {
      id: "architect-gate",
      kind: "agent",
      roomId: "architect",
      department: "architect"
    },
    {
      id: "architect-reviewer",
      kind: "agent",
      roomId: "architect",
      department: "architect"
    },
    {
      id: "ba-assistant",
      kind: "agent",
      roomId: "management",
      department: "ba"
    },
    {
      id: "claude",
      kind: "agent",
      roomId: "lobby",
      department: null
    },
    {
      id: "cyber-security-reviewer",
      kind: "agent",
      roomId: "cyber-security",
      department: "cyber-security"
    },
    {
      id: "devops-engineer",
      kind: "agent",
      roomId: "devops",
      department: "devops"
    },
    {
      id: "docs-writer",
      kind: "agent",
      roomId: "docs",
      department: "docs"
    },
    {
      id: "Explore",
      kind: "agent",
      roomId: "lobby",
      department: null
    },
    {
      id: "general-purpose",
      kind: "agent",
      roomId: "lobby",
      department: null
    },
    {
      id: "Plan",
      kind: "agent",
      roomId: "lobby",
      department: null
    },
    {
      id: "po-proxy",
      kind: "agent",
      roomId: "management",
      department: "po"
    },
    {
      id: "programming-backend",
      kind: "agent",
      roomId: "programming",
      department: "programming"
    },
    {
      id: "programming-database",
      kind: "agent",
      roomId: "programming",
      department: "programming"
    },
    {
      id: "programming-frontend",
      kind: "agent",
      roomId: "programming",
      department: "programming"
    },
    {
      id: "programming-infra",
      kind: "agent",
      roomId: "programming",
      department: "programming"
    },
    {
      id: "qa-browser",
      kind: "agent",
      roomId: "qa",
      department: "qa"
    },
    {
      id: "qa-e2e",
      kind: "agent",
      roomId: "qa",
      department: "qa"
    },
    {
      id: "statusline-setup",
      kind: "agent",
      roomId: "lobby",
      department: null
    },
    {
      id: "web-fetch",
      kind: "agent",
      roomId: "lobby",
      department: null
    }
  ]
};
