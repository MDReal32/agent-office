use crate::floor_plan::hair_style::HairStyle;
use std::time::Duration;

use crate::auth::constants::FOUNDER_DESK_PREFIX;
use crate::floor_plan::constants::{FOUNDERS_ROOM_ID, LOBBY_ROOM_ID, SESSION_DESK_PREFIX};

pub const RESERVED_ROOM_IDS: [&str; 2] = [FOUNDERS_ROOM_ID, LOBBY_ROOM_ID];

pub const RESERVED_AGENT_PREFIXES: [&str; 2] = [FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX];

/// Claude Code lists an agent's tools as one string, its names joined by this.
pub const TOOLS_SEPARATOR: &str = ", ";

/// HR is built into the office: its agent can be changed, but never removed.
pub const HR_AGENT_ID: &str = "hr";

pub const ROOMS_KEY: &str = "rooms";

/// The MCP server that gives the office's agents its own tools.
pub const OFFICE_TOOLS_SERVER: &str = "office";

pub const PROPOSE_AGENT_TOOL: &str = "propose_agent";

pub const PROPOSE_AGENT_DESCRIPTION: &str = "Opens an agent in the founders' Rooms and agents editor on the office page, filled in, for them to check, change and save. Use it instead of pasting an agent into the chat. \
Give the whole agent: a new one, or with `changing` set to a saved agent's id, that agent as it should be after the change. \
`roomId` is the room its department belongs to, an existing one or a new one the founders create on save, null for an agent with no department. \
`note` says in a sentence or two what to check before saving. Nothing is saved until a founder saves it, and only the superadmin sees and saves a change to a saved agent.";

pub const AGENT_PROPOSED_ANSWER: &str = "The agent is open in the founders' Rooms and agents editor, filled in. Nothing is saved until a founder checks and saves it, so tell them it is waiting there.";

pub const AGENT_CHANGE_PROPOSED_ANSWER: &str = "The change is open in the superadmin's Rooms and agents editor, filled in. Nothing is saved until the superadmin checks and saves it, and nobody else sees it, so tell the founder it is waiting for the superadmin.";

/// `ROSTER_ID_PATTERN` in `@agent-office/api`, which `is_roster_id` checks here.
pub const ROSTER_ID_PATTERN: &str = "^[a-z0-9]+(?:-[a-z0-9]+)*$";

/// `ROSTER_ID_MAX_LENGTH` in `@agent-office/api`: an id also names a file and a branch.
pub const ROSTER_ID_MAX_LENGTH: usize = 64;

pub const HEX_COLOR_PATTERN: &str = "^#[0-9a-fA-F]{6}$";

pub const AGENT_DRAFT_MESSAGE_MAX_LENGTH: usize = 4000;

pub const AGENT_DRAFT_MAX_MESSAGES: usize = 40;

pub const AGENT_INSTRUCTIONS_MAX_LENGTH: usize = 50_000;

/// Claude Code reads every agent's description into each session, so a long one costs every turn.
pub const AGENT_DESCRIPTION_MAX_LENGTH: usize = 5000;

/// The longest a name in an agent may be, such as its model, a tool or its person's name.
pub const AGENT_NAME_MAX_LENGTH: usize = 200;

pub const AGENT_TOOLS_MAX: usize = 100;

/// Editing `office.yml` in place slows down much faster than a room grows.
pub const ROOM_DEPARTMENTS_MAX: usize = 100;

pub const AGENT_DRAFT_MODEL: &str = "sonnet";

pub const AGENT_DRAFT_TIMEOUT: Duration = Duration::from_mins(2);

/// How much of the workspace's `CLAUDE.md` a draft is given, so a long one can't crowd out the request.
pub const PROJECT_NOTES_MAX_LENGTH: usize = 20_000;

pub const PROJECT_NOTES_FILE: &str = "CLAUDE.md";

pub const AGENT_DRAFT_INSTRUCTIONS: &str = "You design Claude Code subagents for a software team's agent office, where each agent sits at a desk in a room, in its department, drawn as a person.
A founder tells you in a conversation what agent they want, and how to change it. After their newest message, answer with the whole agent as it should now be, keeping everything they didn't ask to change, and a short reply.
Answer only in the structured output asked for. Don't use any other tool.
reply: one or two sentences to the founder saying what you drafted or changed, or one question when the request is too unclear to draft.
roomId: the office room the agent's department belongs to, an existing one when one fits, otherwise a new short lowercase hyphenated room id such as engineering; null only when the agent has no department.
department: one of that room's departments when one fits, otherwise a new short lowercase hyphenated id such as frontend.
id: a short lowercase hyphenated role name, such as frontend-programmer, unlike any agent the office already has. When the founder is changing a saved agent, keep its id.
description: one or two sentences saying what the agent does and when Claude Code should hand it work, since Claude Code reads it to choose an agent.
model: fable for the hardest design, judgement and review, opus for programming and other demanding work, sonnet for everyday work, haiku for quick simple work, or null for the session's model. When unsure, pick the more capable one.
backupModel: the model the agent goes on with when its own is unavailable or its limit is reached, always another one: opus behind fable, sonnet behind opus, opus behind sonnet or haiku; null only when model is null.
effort: how hard it thinks: xhigh for programming, design and review, high for other work that needs care, medium or low for quick simple work, or null for the model's own default.
tools: the fewest Claude Code tools the role needs, from Read, Grep, Glob, Edit, Write, Bash, WebSearch, WebFetch, NotebookEdit, TodoWrite; an empty list gives it every tool. A role that only reads and reports gets no Edit, Write or Bash.
person: a believable first name, common where the company is and unlike the other agents' names, a gender, and a look: hex colours for skin, hair, top and bottom, a hair style, glasses, and a beard only for a man.
instructions: the agent's system prompt in Markdown, written to the agent as \"You are…\": its role, what it owns, how it works in this workspace, what it hands back, and what it leaves to others. Ground it in the workspace's own notes when they are given.";

/// What every agent template's instructions end with, after those of its role.
pub const EVERY_TEMPLATE_INSTRUCTIONS: &str = include_str!("../../agent-templates/every-role.md");

/// What a generated look is drawn from, all of it told apart in the 3D office.
pub const SKIN_COLORS: [&str; 9] = [
    "#f6d3b8", "#f1c7a5", "#e8b896", "#e0ac85", "#d8a47f", "#c68642", "#a86f45", "#8d5524", "#5c3a21",
];

pub const HAIR_COLORS: [&str; 9] = [
    "#0c0a09", "#1c1917", "#2b1b12", "#451a03", "#78350f", "#7c2d12", "#a16207", "#d6a75c", "#57534e",
];

pub const TOP_COLORS: [&str; 16] = [
    "#ea580c", "#e11d48", "#db2777", "#c026d3", "#7c3aed", "#4338ca", "#2563eb", "#0369a1", "#0891b2", "#0f766e",
    "#16a34a", "#65a30d", "#ca8a04", "#b45309", "#991b1b", "#64748b",
];

pub const BOTTOM_COLORS: [&str; 7] = [
    "#0f172a", "#1e293b", "#1f2937", "#334155", "#374151", "#312e81", "#44403c",
];

pub const WOMEN_HAIR: [HairStyle; 5] = [
    HairStyle::Long,
    HairStyle::Bun,
    HairStyle::Ponytail,
    HairStyle::Curly,
    HairStyle::Short,
];

pub const MEN_HAIR: [HairStyle; 3] = [HairStyle::Short, HairStyle::Curly, HairStyle::Bald];
