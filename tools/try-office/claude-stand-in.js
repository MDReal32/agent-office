import { randomUUID } from "node:crypto";
import { createInterface } from "node:readline";

const sessionId = randomUUID();

const send = message => process.stdout.write(`${JSON.stringify({ session_id: sessionId, ...message })}\n`);

const readText = content =>
  typeof content === "string" ? content : content.flatMap(({ text }) => (text ? [text] : [])).join("\n");

const answer = text => {
  const reply = `This is a try office, so nobody really thinks here. I heard: “${text}”`;
  const content = [{ type: "text", text: reply }];
  send({ type: "system", subtype: "init" });
  send({ type: "assistant", parent_tool_use_id: null, message: { role: "assistant", model: "stand-in", content } });
  send({ type: "result", subtype: "success", is_error: false, result: reply, total_cost_usd: 0 });
};

for await (const line of createInterface({ input: process.stdin })) {
  const message = JSON.parse(line);
  if (message.type === "control_request") {
    send({
      type: "control_response",
      response: { subtype: "success", request_id: message.request_id, response: {} }
    });
  } else if (message.type === "user") {
    answer(readText(message.message.content));
  }
}
