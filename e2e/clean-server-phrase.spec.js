import assert from "node:assert/strict";
import { after, before, describe, it } from "node:test";
import { setTimeout as wait } from "node:timers/promises";

import { askOffice } from "./support/ask-office.js";
import { CLEAN_PHRASES, COORDINATOR, LONGEST_MESSAGE, NO_DISCORD_ANSWER, QUIET_MS } from "./support/const.js";
import { openChat } from "./support/open-chat.js";
import { readWork } from "./support/read-work.js";
import { startShopOffice } from "./support/start-shop-office.js";

const OTHER_LETTER_CASE = [
  "CLEAN THE SERVER",
  "Clean Up The Discord Server",
  "ПОЧИСТИ СЕРВЕР",
  "Очисти Дискорд",
  "SERVERİ TƏMİZLƏ",
  "DİSCORDU TƏMİZLƏ"
];

const WORDS_AROUND = [
  "Please clean the server now",
  "Clean up Discord, please!",
  "  clean   the   server  ",
  "пожалуйста, почисти сервер",
  "zəhmət olmasa serveri təmizlə"
];

const NOW_IN_ITS_LANGUAGE = [
  "почисти сервер сейчас",
  "Пожалуйста, очисти дискорд сейчас",
  "serveri təmizlə indi",
  "indi discordu təmizlə",
  "İndi serveri təmizlə",
  "ПОЧИСТИ ДИСКОРД СЕЙЧАС"
];

const NO_WISH_TO_CLEAN = [
  "clean the kitchen",
  "don't clean the server",
  "do not clean the server",
  "clean the server #3",
  "shop clean the server",
  "clean the server\nand the kitchen"
];

describe("the phrase that cleans the Discord server, written in the chat of an office with no Discord", () => {
  let office;
  let chat;

  before(async () => {
    office = await startShopOffice();
    chat = await openChat(office);
  });

  after(async () => {
    chat?.leave();
    await office?.stop();
  });

  for (const phrase of CLEAN_PHRASES) {
    it(`answers “${phrase}” that there is nothing to clean`, async () => {
      assert.equal(await askOffice(chat, phrase), NO_DISCORD_ANSWER);
    });
  }

  for (const text of OTHER_LETTER_CASE) {
    it(`reads “${text}” whatever its letter case`, async () => {
      assert.equal(await askOffice(chat, text), NO_DISCORD_ANSWER);
    });
  }

  for (const text of WORDS_AROUND) {
    it(`reads “${text}” with the words and signs around the phrase`, async () => {
      assert.equal(await askOffice(chat, text), NO_DISCORD_ANSWER);
    });
  }

  for (const text of NOW_IN_ITS_LANGUAGE) {
    it(`reads “${text}”, where “now” is in the phrase's own language`, async () => {
      assert.equal(await askOffice(chat, text), NO_DISCORD_ANSWER);
    });
  }

  for (const text of NO_WISH_TO_CLEAN) {
    it(`takes ${JSON.stringify(text)} for no wish to clean`, async () => {
      const answer = await askOffice(chat, text);

      assert.ok(!answer.includes(NO_DISCORD_ANSWER), answer);
      assert.ok(!answer.includes("cleaning the Discord server"), answer);
    });
  }

  it("answers the phrase while the plan's limits hold everything else back", async () => {
    assert.match(await askOffice(chat, "what do you think of the weather"), /our Claude limit is used up for now/);
    assert.equal(await askOffice(chat, "clean the server"), NO_DISCORD_ANSWER);
  });

  it("answers each one when the phrase is written twice at once, and says nothing more", async () => {
    const heard = chat.messages().length;
    const listAnswers = () =>
      chat
        .messages()
        .slice(heard)
        .filter(message => message.actorId === COORDINATOR)
        .flatMap(message => message.text.split("\n\n"));

    const taken = await Promise.all([chat.write("clean the server"), chat.write("clean the server")]);
    assert.deepEqual(
      taken.map(response => response.status),
      [202, 202]
    );
    await chat.waitFor(() => listAnswers().length >= 2);
    await wait(QUIET_MS);

    assert.deepEqual(listAnswers(), [NO_DISCORD_ANSWER, NO_DISCORD_ANSWER]);
  });

  it("reads the phrase at the end of a very long message", async () => {
    const text = `${"please ".repeat(2_000)}clean the server`;

    assert.equal(await askOffice(chat, text), NO_DISCORD_ANSWER);
  });

  it("takes neither a message longer than the chat allows nor one without text", async () => {
    const heard = chat.messages().length;
    const tooLong = await chat.write(`${"please ".repeat(LONGEST_MESSAGE / 5)}clean the server`);
    const empty = await chat.write("   ");

    assert.equal(tooLong.status, 400);
    assert.equal((await tooLong.json()).message, `text: must be at most ${LONGEST_MESSAGE} characters`);
    assert.equal(empty.status, 400);
    assert.equal((await empty.json()).message, "a message needs text or an image");
    await wait(QUIET_MS);
    assert.equal(chat.messages().length, heard);
  });

  it("changes nothing of the work the page shows", async () => {
    const shown = await readWork(office);
    await askOffice(chat, "clean the server");

    assert.deepEqual(await readWork(office), shown);
  });

  it("still answers “status”, “pause” and “resume”, and reads the phrase while the work is paused", async () => {
    assert.match(await askOffice(chat, "status"), /shop: nothing to do/);
    assert.equal(
      await askOffice(chat, "pause"),
      "Okay, we stop here. Everyone saves their work first. Say “resume” when you want us back."
    );
    assert.equal(await askOffice(chat, "clean the server"), NO_DISCORD_ANSWER);
    assert.equal(await askOffice(chat, "resume"), "We're back on it.");
  });

  it("takes the phrase behind a project's name for work on that project, which the owner can drop again", async () => {
    const taken = await askOffice(chat, "shop: clean the server");
    const number = taken.match(/“clean the server” is #(\d+) for shop/)?.[1];

    assert.ok(number, taken);
    assert.equal(await askOffice(chat, `cancel #${number}`), "Okay, “clean the server” is dropped.");
    assert.match(await askOffice(chat, "status"), /shop: nothing to do/);
  });
});

describe("an office with no Discord that answered the phrase and starts again", () => {
  let office;
  let chat;

  after(async () => {
    chat?.leave();
    await office?.stop();
  });

  it("shows the chat as it was and answers nothing a second time", async () => {
    office = await startShopOffice();
    chat = await openChat(office);
    assert.equal(await askOffice(chat, "clean the server"), NO_DISCORD_ANSWER);
    chat.leave();
    await office.stop();

    office = await startShopOffice(office.place);
    chat = await openChat(office);
    await wait(QUIET_MS);

    const restored = chat.events.filter(event => event.type === "chat.restored").flatMap(event => event.messages);
    assert.deepEqual(
      restored.map(message => [message.actorId, message.text]),
      [
        ["founder-octocat", "clean the server"],
        [COORDINATOR, NO_DISCORD_ANSWER]
      ]
    );
    assert.deepEqual(chat.messages(), []);
  });
});
