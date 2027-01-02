import { randomUUID } from "node:crypto";
import { createInterface } from "node:readline";

const HOME_SERVER = "office-home";
const DISCONNECT_REPOSITORY = "disconnect_repository";
const PROJECT_MARK = /^\[[^\]]+\] /;
const DISCONNECT_COMMAND = /^\/?disconnect\s+(\S+)$/i;
const BETWEEN_MESSAGES = "\n\n";

const sessionId = randomUUID();
const waiting = new Map();
let servers = [];

const write = message => process.stdout.write(`${JSON.stringify(message)}\n`);

const send = message => write({ session_id: sessionId, ...message });

const readText = content =>
  typeof content === "string" ? content : content.flatMap(({ text }) => (text ? [text] : [])).join("\n");

const reply = text => {
  const content = [{ type: "text", text }];
  send({ type: "assistant", parent_tool_use_id: null, message: { role: "assistant", model: "stand-in", content } });
  send({ type: "result", subtype: "success", is_error: false, result: text, total_cost_usd: 0 });
};

/**
 * The repositories a turn asks to disconnect, when it asks nothing else. The office hands over what the owner wrote
 * in several messages as one, with a blank line between them and their project's name in front.
 */
const readRepositories = text => {
  const commands = text
    .replace(PROJECT_MARK, "")
    .split(BETWEEN_MESSAGES)
    .map(message => message.trim().match(DISCONNECT_COMMAND));

  return commands.every(Boolean) ? commands.map(([, repository]) => repository) : [];
};

const readToolAnswer = ({ subtype, error, response }) => {
  if (subtype !== "success") {
    return error;
  }
  const { error: refusal, result } = response.mcp_response;

  return refusal ? refusal.message : readText(result.content);
};

const callTool = (server, name, input) => {
  const requestId = randomUUID();
  const message = { jsonrpc: "2.0", id: requestId, method: "tools/call", params: { name, arguments: input } };
  const { promise, resolve } = Promise.withResolvers();
  waiting.set(requestId, resolve);
  write({
    type: "control_request",
    request_id: requestId,
    request: { subtype: "mcp_message", server_name: server, message }
  });

  return promise.then(readToolAnswer);
};

const disconnect = async repositories => {
  const said = [];
  for (const repository of repositories) {
    said.push(await callTool(HOME_SERVER, DISCONNECT_REPOSITORY, { repository }));
  }

  return said.join(BETWEEN_MESSAGES);
};

/**
 * Only a session the office gave the home's tools can ask for a disconnect, as with the real Claude Code. Every
 * other session, and every other message, gets its own words back.
 */
const answer = text => {
  const repositories = servers.includes(HOME_SERVER) ? readRepositories(text) : [];
  send({ type: "system", subtype: "init" });
  if (repositories.length === 0) {
    reply(`This is a try office, so nobody really thinks here. I heard: “${text}”`);
    return;
  }
  disconnect(repositories).then(reply);
};

const answerControlRequest = ({ request_id: requestId, request }) => {
  if (request.subtype === "initialize") {
    servers = request.sdkMcpServers ?? [];
  }
  write({ type: "control_response", response: { subtype: "success", request_id: requestId, response: {} } });
};

const takeControlResponse = response => {
  waiting.get(response.request_id)?.(response);
  waiting.delete(response.request_id);
};

for await (const line of createInterface({ input: process.stdin })) {
  const message = JSON.parse(line);
  if (message.type === "control_request") {
    answerControlRequest(message);
  } else if (message.type === "control_response") {
    takeControlResponse(message.response);
  } else if (message.type === "user") {
    answer(readText(message.message.content));
  }
}
