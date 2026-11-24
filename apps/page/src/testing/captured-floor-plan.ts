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
      department: "pm",
      person: {
        name: "Aysel",
        gender: "female",
        look: {
          skin: "#f1c7a5",
          hair: "bun",
          hairColor: "#3b2416",
          top: "#7c3aed",
          bottom: "#1f2937",
          glasses: true,
          beard: false
        }
      }
    },
    {
      id: "founder",
      kind: "person",
      roomId: "founders",
      department: null,
      person: null
    },
    {
      id: "architect-gate",
      kind: "agent",
      roomId: "architect",
      department: "architect",
      person: {
        name: "Kamran",
        gender: "male",
        look: {
          skin: "#d39a72",
          hair: "short",
          hairColor: "#7a7a7a",
          top: "#1d4ed8",
          bottom: "#111827",
          glasses: true,
          beard: true
        }
      }
    },
    {
      id: "architect-reviewer",
      kind: "agent",
      roomId: "architect",
      department: "architect",
      person: {
        name: "Leyla",
        gender: "female",
        look: {
          skin: "#f1c7a5",
          hair: "ponytail",
          hairColor: "#1c1410",
          top: "#4338ca",
          bottom: "#1f2937",
          glasses: true,
          beard: false
        }
      }
    },
    {
      id: "ba-assistant",
      kind: "agent",
      roomId: "management",
      department: "ba",
      person: {
        name: "Nigar",
        gender: "female",
        look: {
          skin: "#e0ac84",
          hair: "long",
          hairColor: "#3b2416",
          top: "#db2777",
          bottom: "#334155",
          glasses: false,
          beard: false
        }
      }
    },
    {
      id: "claude",
      kind: "agent",
      roomId: "lobby",
      department: null,
      person: null
    },
    {
      id: "cyber-security-reviewer",
      kind: "agent",
      roomId: "cyber-security",
      department: "cyber-security",
      person: {
        name: "Tural",
        gender: "male",
        look: {
          skin: "#a86f4c",
          hair: "bald",
          hairColor: "#1c1410",
          top: "#111827",
          bottom: "#374151",
          glasses: false,
          beard: true
        }
      }
    },
    {
      id: "devops-engineer",
      kind: "agent",
      roomId: "devops",
      department: "devops",
      person: {
        name: "Elvin",
        gender: "male",
        look: {
          skin: "#e0ac84",
          hair: "curly",
          hairColor: "#3b2416",
          top: "#ea580c",
          bottom: "#1e3a8a",
          glasses: false,
          beard: false
        }
      }
    },
    {
      id: "docs-writer",
      kind: "agent",
      roomId: "docs",
      department: "docs",
      person: {
        name: "Sevda",
        gender: "female",
        look: {
          skin: "#c98e64",
          hair: "curly",
          hairColor: "#6b4226",
          top: "#65a30d",
          bottom: "#3f3f46",
          glasses: true,
          beard: false
        }
      }
    },
    {
      id: "Explore",
      kind: "agent",
      roomId: "lobby",
      department: null,
      person: null
    },
    {
      id: "general-purpose",
      kind: "agent",
      roomId: "lobby",
      department: null,
      person: null
    },
    {
      id: "Plan",
      kind: "agent",
      roomId: "lobby",
      department: null,
      person: null
    },
    {
      id: "po-proxy",
      kind: "agent",
      roomId: "management",
      department: "po",
      person: {
        name: "Rashad",
        gender: "male",
        look: {
          skin: "#c98e64",
          hair: "short",
          hairColor: "#1c1410",
          top: "#0f766e",
          bottom: "#1e293b",
          glasses: false,
          beard: true
        }
      }
    },
    {
      id: "programming-backend",
      kind: "agent",
      roomId: "programming",
      department: "programming",
      person: {
        name: "Orkhan",
        gender: "male",
        look: {
          skin: "#f1c7a5",
          hair: "short",
          hairColor: "#6b4226",
          top: "#475569",
          bottom: "#1e293b",
          glasses: false,
          beard: false
        }
      }
    },
    {
      id: "programming-database",
      kind: "agent",
      roomId: "programming",
      department: "programming",
      person: {
        name: "Gunel",
        gender: "female",
        look: {
          skin: "#d39a72",
          hair: "long",
          hairColor: "#1c1410",
          top: "#0891b2",
          bottom: "#27272a",
          glasses: true,
          beard: false
        }
      }
    },
    {
      id: "programming-frontend",
      kind: "agent",
      roomId: "programming",
      department: "programming",
      person: {
        name: "Ulviyya",
        gender: "female",
        look: {
          skin: "#e0ac84",
          hair: "ponytail",
          hairColor: "#a8743f",
          top: "#c026d3",
          bottom: "#1f2937",
          glasses: false,
          beard: false
        }
      }
    },
    {
      id: "programming-infra",
      kind: "agent",
      roomId: "programming",
      department: "programming",
      person: {
        name: "Farid",
        gender: "male",
        look: {
          skin: "#8d5a3b",
          hair: "short",
          hairColor: "#1c1410",
          top: "#b45309",
          bottom: "#292524",
          glasses: false,
          beard: true
        }
      }
    },
    {
      id: "qa-browser",
      kind: "agent",
      roomId: "qa",
      department: "qa",
      person: {
        name: "Narmin",
        gender: "female",
        look: {
          skin: "#a86f4c",
          hair: "bun",
          hairColor: "#1c1410",
          top: "#dc2626",
          bottom: "#1e293b",
          glasses: false,
          beard: false
        }
      }
    },
    {
      id: "qa-e2e",
      kind: "agent",
      roomId: "qa",
      department: "qa",
      person: {
        name: "Murad",
        gender: "male",
        look: {
          skin: "#d39a72",
          hair: "short",
          hairColor: "#3b2416",
          top: "#16a34a",
          bottom: "#334155",
          glasses: true,
          beard: false
        }
      }
    },
    {
      id: "statusline-setup",
      kind: "agent",
      roomId: "lobby",
      department: null,
      person: null
    },
    {
      id: "web-fetch",
      kind: "agent",
      roomId: "lobby",
      department: null,
      person: null
    }
  ]
};
