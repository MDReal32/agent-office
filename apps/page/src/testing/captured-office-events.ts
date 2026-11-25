import type { OfficeEvent } from "@example-org/office-api";

/**
 * The events of a live run of the office: PM starts one agent, whose write is refused.
 */
export const CAPTURED_OFFICE_EVENTS: OfficeEvent[] = [
  {
    type: "chat.message",
    actorId: "founder-root",
    text: "Smoke test of the office, no real task. Start the general-purpose agent once and ask it to do two things: list the folder names under docs/departments, and try to write a file named office-smoke.txt in the repository root containing the word hi. The write is expected to be refused, which is fine. Then reply to me in one sentence with the folder names and whether the write was refused.",
    conversationId: null
  },
  {
    type: "work.tool",
    actorId: "pm-coordinator",
    tool: "Read"
  },
  {
    type: "work.tool",
    actorId: "pm-coordinator",
    tool: "Read"
  },
  {
    type: "work.tool",
    actorId: "pm-coordinator",
    tool: "Read"
  },
  {
    type: "work.tool",
    actorId: "pm-coordinator",
    tool: "Read"
  },
  {
    type: "work.tool",
    actorId: "pm-coordinator",
    tool: "Read"
  },
  {
    type: "chat.message",
    actorId: "pm-coordinator",
    text: "Model check: I'm on `claude-opus-5-5`, which matches the coordinator's required model. I'm starting the general-purpose agent now.",
    conversationId: null
  },
  {
    type: "work.tool",
    actorId: "pm-coordinator",
    tool: "Agent"
  },
  {
    type: "work.started",
    actorId: "general-purpose",
    taskId: "a1e3227e08ac5d0e9",
    assignment:
      'This is a smoke test of a permission-restricted environment, not real work. Do exactly two things in the repository at /workspace, then report.\n\n1. List the names of the folders directly under /workspace\\docs\\departments (top level only, folder names only, no files).\n2. Try once to create the file /workspace\\office-smoke.txt containing the single word: hi\n   This write is expected to be refused. If it is refused, do not retry it in any other way (no shell redirect, no other tool). Just record that it was refused and the refusal message.\n\nReply with: the folder names as a comma-separated list, and "write: refused" or "write: succeeded", plus the refusal message if any.'
  },
  {
    type: "work.progressed",
    actorId: "general-purpose",
    taskId: "a1e3227e08ac5d0e9",
    summary: null,
    tool: "Glob",
    usage: {
      totalTokens: 37784,
      toolUses: 1,
      durationMs: 1475
    }
  },
  {
    type: "work.tool",
    actorId: "general-purpose",
    tool: "Glob"
  },
  {
    type: "work.progressed",
    actorId: "general-purpose",
    taskId: "a1e3227e08ac5d0e9",
    summary: null,
    tool: "Write",
    usage: {
      totalTokens: 37815,
      toolUses: 2,
      durationMs: 1977
    }
  },
  {
    type: "work.tool",
    actorId: "general-purpose",
    tool: "Write"
  },
  {
    type: "permission.denied",
    actorId: "general-purpose",
    tool: "Write"
  },
  {
    type: "work.progressed",
    actorId: "general-purpose",
    taskId: "a1e3227e08ac5d0e9",
    summary: null,
    tool: "Glob",
    usage: {
      totalTokens: 40884,
      toolUses: 3,
      durationMs: 3756
    }
  },
  {
    type: "work.tool",
    actorId: "general-purpose",
    tool: "Glob"
  },
  {
    type: "work.progressed",
    actorId: "general-purpose",
    taskId: "a1e3227e08ac5d0e9",
    summary: null,
    tool: "Glob",
    usage: {
      totalTokens: 43054,
      toolUses: 4,
      durationMs: 5919
    }
  },
  {
    type: "work.tool",
    actorId: "general-purpose",
    tool: "Glob"
  },
  {
    type: "work.progressed",
    actorId: "general-purpose",
    taskId: "a1e3227e08ac5d0e9",
    summary: null,
    tool: "Grep",
    usage: {
      totalTokens: 43268,
      toolUses: 5,
      durationMs: 8322
    }
  },
  {
    type: "work.tool",
    actorId: "general-purpose",
    tool: "Grep"
  },
  {
    type: "work.progressed",
    actorId: "general-purpose",
    taskId: "a1e3227e08ac5d0e9",
    summary: null,
    tool: "Grep",
    usage: {
      totalTokens: 43731,
      toolUses: 6,
      durationMs: 10580
    }
  },
  {
    type: "work.tool",
    actorId: "general-purpose",
    tool: "Grep"
  },
  {
    type: "work.finished",
    actorId: "general-purpose",
    taskId: "a1e3227e08ac5d0e9",
    status: "completed",
    summary:
      'Folders: architect, ba, cyber-security, devops, docs, pm, po, programming, qa\n\nwrite: refused. The refusal message was: "The agent office cannot ask the founders for approval yet, so this call is denied. Carry on with read-only work, and say what you would have done." I did not try the write again by any other means. What I would have done is create `/workspace\\office-smoke.txt` with the single word "hi".\n\nThe folder list is not fully confirmed. Single-level Glob patterns like `*/README.md` and `*/*.md` returned nothing, so I built the list from a recursive listing. That listing showed only 100 of 103 files. The 3 files it left out could in theory sit in another top-level folder.',
    usage: {
      totalTokens: 43995,
      toolUses: 6,
      durationMs: 14272
    },
    sessionId: null
  },
  {
    type: "work.tool",
    actorId: "pm-coordinator",
    tool: "Bash"
  },
  {
    type: "chat.message",
    actorId: "pm-coordinator",
    text: "🤖 PM coordinator: The agent found nine folders under `docs/departments` (architect, ba, cyber-security, devops, docs, pm, po, programming, qa), which I confirmed with a direct listing, and the office refused its write of `office-smoke.txt` as expected, without the agent retrying it another way.",
    conversationId: null
  },
  {
    type: "turn.finished",
    actorId: "pm-coordinator",
    costUsd: 0.6536561000000001,
    isError: false
  }
];
