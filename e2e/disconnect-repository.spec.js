import assert from "node:assert/strict";
import { chmodSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { after, before, describe, it } from "node:test";
import { setTimeout as wait } from "node:timers/promises";

import { askOffice } from "./support/ask-office.js";
import {
  ANSWER_LIMIT_MS,
  COORDINATOR,
  DISCONNECTED_FOLDER,
  describeAskedDisconnect,
  describeDisconnected,
  describeHeard,
  describeNotConnected,
  describeUnanswered,
  HOME_COORDINATOR,
  POLL_MS,
  QUIET_MS
} from "./support/const.js";
import {
  acceptDisconnection,
  declineDisconnection,
  readDisconnection,
  waitForDisconnection
} from "./support/disconnection.js";
import {
  countEvents,
  listAgents,
  listRooms,
  readFloorPlan,
  showsRepository,
  waitForFloorPlan
} from "./support/floor-plan.js";
import { openChat } from "./support/open-chat.js";
import { prepareOfficeHome } from "./support/prepare-office-home.js";
import { readGit, readHome } from "./support/read-home.js";
import { startOfficeHome } from "./support/start-office-home.js";
import { startProgramIn } from "./support/start-program-in.js";
import { startShopOffice } from "./support/start-shop-office.js";

const CHANGED = "disconnection.changed";

/** Waits until every page got one more word from the office that the window changed than it had. */
const waitForWindowChange = (pages, had) =>
  Promise.all(pages.map((page, index) => page.waitFor(() => countEvents(page, CHANGED) > had[index])));

const countWindowChanges = pages => pages.map(page => countEvents(page, CHANGED));

/** The message a page got that says `text`, once it came. */
const waitForMessage = (page, text) => page.waitFor(messages => messages.find(message => message.text === text));

const readKept = (workspace, name) => join(workspace, DISCONNECTED_FOLDER, name);

const findCoordinator = plan => plan.occupants.find(occupant => occupant.id === HOME_COORDINATOR);

describe("an office home of shop and blog whose owner disconnects both from the chat", () => {
  let office;
  let page;
  let otherPage;
  let pages;
  let workspace;
  let shopProgram;
  let blogProgram;
  let first;
  let firstPlan;

  before(async () => {
    office = await startOfficeHome();
    workspace = office.place.workspace;
    page = await openChat(office);
    otherPage = await openChat(office);
    pages = [page, otherPage];
    shopProgram = startProgramIn(join(workspace, "repos", "shop"));
    blogProgram = startProgramIn(join(workspace, "repos", "blog"));
    first = readHome(workspace);
    firstPlan = readFloorPlan(page);
  });

  after(async () => {
    shopProgram?.stop();
    blogProgram?.stop();
    page?.leave();
    otherPage?.leave();
    await office?.stop();
  });

  it("starts with the rooms and agents of both repositories and a master coordinator", () => {
    assert.ok(showsRepository(firstPlan, "shop"), JSON.stringify(listRooms(firstPlan)));
    assert.ok(showsRepository(firstPlan, "blog"), JSON.stringify(listRooms(firstPlan)));
    assert.deepEqual(listAgents(firstPlan), [
      "blog-coordinator",
      "blog:server",
      "blog:web",
      HOME_COORDINATOR,
      "shop-coordinator",
      "shop:server",
      "shop:web"
    ]);
    assert.deepEqual(findCoordinator(firstPlan)?.coordination, { repository: null, isMaster: true });
    assert.deepEqual(first.repositories, ["blog", "shop"]);
    assert.deepEqual(first.kept, []);
    assert.equal(first.status, "");
  });

  it("answers “disconnect” with no name and opens no window on any page", async () => {
    const had = countWindowChanges(pages);

    const answer = await askOffice(page, "disconnect", HOME_COORDINATOR);
    await wait(QUIET_MS);

    assert.ok(answer.length > 0);
    assert.deepEqual(countWindowChanges(pages), had);
    assert.equal(await readDisconnection(office), null);
    assert.deepEqual(readHome(workspace), first);
    assert.deepEqual(listRooms(readFloorPlan(otherPage)), listRooms(firstPlan));
  });

  it("answers a name that isn't connected with the names that are, and opens no window", async () => {
    const had = countWindowChanges(pages);

    assert.equal(
      await askOffice(page, "disconnect news", HOME_COORDINATOR),
      describeNotConnected("news", ["shop", "blog"])
    );
    await wait(QUIET_MS);
    assert.deepEqual(countWindowChanges(pages), had);
    assert.equal(await readDisconnection(office), null);
  });

  it("asks in a window on both open pages for “disconnect shop”, and changes nothing yet", async () => {
    const had = countWindowChanges(pages);

    assert.equal(await askOffice(page, "disconnect shop", HOME_COORDINATOR), describeAskedDisconnect("shop"));
    await waitForWindowChange(pages, had);

    const asked = await readDisconnection(office);
    assert.equal(typeof asked.id, "string");
    assert.deepEqual(
      { ...asked, id: undefined },
      {
        id: undefined,
        name: "shop",
        github: "example-org/shop",
        address: "https://github.com/example-org/shop",
        unfinishedFeatures: 0,
        runningAgents: 0,
        folder: readKept(workspace, "shop"),
        state: "asked"
      }
    );
    assert.deepEqual(readHome(workspace), first);
    assert.ok(showsRepository(readFloorPlan(otherPage), "shop"));
  });

  it("answers a second disconnect that the window asks first, and keeps asking about shop", async () => {
    const asked = await readDisconnection(office);

    assert.equal(await askOffice(page, "disconnect blog", HOME_COORDINATOR), describeUnanswered("shop"));
    assert.deepEqual(await readDisconnection(office), asked);
  });

  it("closes the window on both pages when the owner says no, and changes nothing", async () => {
    const asked = await readDisconnection(office);
    const had = countWindowChanges(pages);

    const answer = await declineDisconnection(office, asked.id);
    assert.equal(answer.status, 204);
    await waitForWindowChange(pages, had);
    await wait(QUIET_MS);

    assert.equal(await readDisconnection(office), null);
    assert.deepEqual(readHome(workspace), first);
    assert.ok(showsRepository(readFloorPlan(page), "shop"));
    assert.ok(showsRepository(readFloorPlan(otherPage), "shop"));
    assert.equal(shopProgram.hasEnded(), false);
  });

  it("asks again for “/disconnect SHOP”, whatever its letter case", async () => {
    const had = countWindowChanges(pages);

    assert.equal(await askOffice(page, "/disconnect SHOP", HOME_COORDINATOR), describeAskedDisconnect("shop"));
    await waitForWindowChange(pages, had);
    const asked = await readDisconnection(office);
    assert.equal(asked.name, "shop");
    assert.equal(asked.state, "asked");
  });

  it("takes shop out once on a yes pressed twice: its rooms leave both pages and the chat says where it is kept", async () => {
    const asked = await readDisconnection(office);
    const folder = readKept(workspace, "shop");
    const done = describeDisconnected("shop", folder);

    const answers = await Promise.all([acceptDisconnection(office, asked.id), acceptDisconnection(office, asked.id)]);
    assert.ok(
      answers.some(answer => answer.status === 202),
      JSON.stringify(answers.map(answer => answer.status))
    );
    const plans = await Promise.all(pages.map(open => waitForFloorPlan(open, plan => !showsRepository(plan, "shop"))));
    const told = await waitForMessage(page, done);
    await waitForMessage(otherPage, done);
    await wait(QUIET_MS);

    assert.equal(told.actorId, HOME_COORDINATOR);
    assert.equal(told.conversationId, null);
    assert.equal(page.messages().filter(message => message.text === done).length, 1);
    assert.equal(await readDisconnection(office), null);
    for (const plan of plans) {
      assert.deepEqual(
        listRooms(plan),
        listRooms(firstPlan).filter(room => !room.startsWith("shop:"))
      );
      assert.deepEqual(listAgents(plan), ["blog:server", "blog:web", HOME_COORDINATOR]);
      assert.equal(findCoordinator(plan).person?.name, "Aysel");
    }
  });

  it("keeps shop's folder as a whole git repository with its .env, and commits its removal in the home", () => {
    const home = readHome(workspace);
    const kept = readKept(workspace, "shop");

    assert.equal(home.subject, "chore: disconnect shop");
    assert.equal(readGit(workspace, "rev-parse", "HEAD~1"), first.head);
    assert.equal(home.status, "");
    assert.deepEqual(home.repositories, ["blog"]);
    assert.deepEqual(home.kept, ["shop"]);
    assert.equal(home.officeConfig, first.officeConfig.replace("  shop:\n    github: example-org/shop\n", ""));
    assert.ok(!home.modules.includes("shop"), home.modules);
    assert.ok(home.modules.includes('[submodule "blog"]'), home.modules);
    assert.ok(!home.moduleSettings.includes("submodule.shop."), home.moduleSettings);
    assert.ok(!home.tracked.includes("repos/shop"), home.tracked);
    assert.ok(home.tracked.includes("repos/blog"), home.tracked);
    assert.deepEqual(readGit(workspace, "show", "--name-only", "--format=", "HEAD").split("\n").sort(), [
      ".gitmodules",
      "office.yml",
      "repos/shop"
    ]);
    assert.equal(readGit(kept, "rev-parse", "--show-toplevel"), kept);
    assert.equal(readGit(kept, "log", "-1", "--format=%s"), "first");
    assert.equal(readFileSync(join(kept, ".env"), "utf8"), "SECRET_OF=shop\n");
    assert.ok(existsSync(join(kept, ".claude", "office", "office.yml")));
  });

  it("ended the program left running in shop's folder, and left the one in blog's running", async () => {
    assert.equal(await shopProgram.waitForEnd(), true);
    assert.equal(blogProgram.hasEnded(), false);
  });

  it("has blog's coordinator answer the owner in the same conversation, which knows only blog now", async () => {
    const plan = readFloorPlan(page);
    const heard = page.messages().length;

    assert.deepEqual(findCoordinator(plan)?.coordination, { repository: "blog", isMaster: false });
    assert.equal(await askOffice(page, "disconnect news", HOME_COORDINATOR), describeNotConnected("news", ["blog"]));
    assert.ok(
      page
        .messages()
        .slice(heard)
        .every(message => message.conversationId === null)
    );
  });

  it("takes the last repository out too, and the home's own coordinator is left", async () => {
    const had = countWindowChanges(pages);
    const before = readHome(workspace);

    assert.equal(await askOffice(page, "disconnect blog", HOME_COORDINATOR), describeAskedDisconnect("blog"));
    await waitForWindowChange(pages, had);
    const asked = await readDisconnection(office);
    assert.equal(asked.name, "blog");
    assert.equal(asked.folder, readKept(workspace, "blog"));

    assert.equal((await acceptDisconnection(office, asked.id)).status, 202);
    const plans = await Promise.all(pages.map(open => waitForFloorPlan(open, plan => !showsRepository(plan, "blog"))));
    await waitForMessage(page, describeDisconnected("blog", readKept(workspace, "blog")));

    for (const plan of plans) {
      assert.deepEqual(
        listRooms(plan),
        listRooms(firstPlan).filter(room => !room.includes(":"))
      );
      assert.deepEqual(listAgents(plan), [HOME_COORDINATOR]);
      assert.equal(findCoordinator(plan).coordination?.repository ?? null, null);
    }
    const home = readHome(workspace);
    assert.equal(home.subject, "chore: disconnect blog");
    assert.equal(readGit(workspace, "rev-parse", "HEAD~1"), before.head);
    assert.equal(home.status, "");
    assert.deepEqual(home.repositories, []);
    assert.deepEqual(home.kept, ["blog", "shop"]);
    assert.ok(home.officeConfig.startsWith(first.officeConfig.slice(0, first.officeConfig.indexOf("repos:"))));
    assert.doesNotMatch(home.officeConfig, /^\s+(blog|shop):/m);
    assert.ok(!home.tracked.includes("repos/"), home.tracked);
    assert.equal(await blogProgram.waitForEnd(), true);
  });

  it("still hears its owner after the last repository left, and says that none can be disconnected", async () => {
    assert.equal(await askOffice(page, "disconnect shop", HOME_COORDINATOR), describeNotConnected("shop", []));
    assert.equal(await readDisconnection(office), null);
  });
});

describe("an office home whose disconnect fails because the folder can't be kept", () => {
  let office;
  let page;
  let workspace;
  let keptFolders;
  let first;
  let problem;

  before(async () => {
    office = await startOfficeHome();
    workspace = office.place.workspace;
    keptFolders = join(workspace, DISCONNECTED_FOLDER);
    page = await openChat(office);
    mkdirSync(join(keptFolders, "shop"), { recursive: true });
    chmodSync(keptFolders, 0o555);
    first = readHome(workspace);
  });

  after(async () => {
    if (keptFolders && existsSync(keptFolders)) {
      chmodSync(keptFolders, 0o755);
    }
    page?.leave();
    await office?.stop();
  });

  it("names the next free folder when one of the repository's name is kept already", async () => {
    assert.equal(await askOffice(page, "disconnect shop", HOME_COORDINATOR), describeAskedDisconnect("shop"));

    const asked = await readDisconnection(office);
    assert.equal(asked.folder, readKept(workspace, "shop-2"));
  });

  it("shows the window failed after yes, and puts everything back as it was", async () => {
    const asked = await readDisconnection(office);

    assert.equal((await acceptDisconnection(office, asked.id)).status, 202);
    const failed = await waitForDisconnection(office, shown => shown?.state === "failed");
    problem = failed.problem;

    assert.equal(failed.name, "shop");
    assert.equal(typeof problem, "string");
    assert.ok(problem.length > 0);
    assert.deepEqual(readHome(workspace), first);
    assert.ok(existsSync(join(workspace, "repos", "shop", ".env")));
    assert.ok(showsRepository(readFloorPlan(page), "shop"));
  });

  it("keeps the repository working after the failure", async () => {
    assert.equal(
      await askOffice(page, "disconnect news", HOME_COORDINATOR),
      describeNotConnected("news", ["shop", "blog"])
    );
  });

  it("says the problem in plain words: it names repos/shop, without the system's words, number or full paths", () => {
    assert.ok(problem.includes("repos/shop"), problem);
    assert.ok(!problem.includes(workspace), problem);
    assert.doesNotMatch(problem, /(^|[\s:"“])\//, problem);
    assert.doesNotMatch(problem, /os error/i, problem);
    assert.doesNotMatch(problem, /permission denied/i, problem);
  });

  it("takes shop out when the owner tries again after the folder can be kept", async () => {
    chmodSync(keptFolders, 0o755);
    const asked = await readDisconnection(office);
    const kept = readKept(workspace, "shop-2");

    assert.equal((await acceptDisconnection(office, asked.id)).status, 202);
    await waitForFloorPlan(page, plan => !showsRepository(plan, "shop"));
    await waitForMessage(page, describeDisconnected("shop", kept));

    const home = readHome(workspace);
    assert.equal(await readDisconnection(office), null);
    assert.equal(home.subject, "chore: disconnect shop");
    assert.equal(home.status, "");
    assert.deepEqual(home.repositories, ["blog"]);
    assert.deepEqual(home.kept, ["shop", "shop-2"]);
    assert.equal(readGit(kept, "rev-parse", "--show-toplevel"), kept);
    assert.equal(readFileSync(join(kept, ".env"), "utf8"), "SECRET_OF=shop\n");
  });
});

describe("an office home that starts again after a repository was disconnected", () => {
  let office;
  let page;

  after(async () => {
    page?.leave();
    await office?.stop();
  });

  it("still has the repository out, and its chat and its coordinator know it", async () => {
    office = await startOfficeHome();
    const { workspace } = office.place;
    const done = describeDisconnected("shop", readKept(workspace, "shop"));
    page = await openChat(office);
    assert.equal(await askOffice(page, "disconnect shop", HOME_COORDINATOR), describeAskedDisconnect("shop"));
    const asked = await readDisconnection(office);
    assert.equal((await acceptDisconnection(office, asked.id)).status, 202);
    await waitForMessage(page, done);
    const left = readHome(workspace);
    page.leave();
    await office.stop();

    office = await startOfficeHome(office.place);
    page = await openChat(office);
    await wait(QUIET_MS);

    assert.ok(!showsRepository(readFloorPlan(page), "shop"));
    assert.ok(showsRepository(readFloorPlan(page), "blog"));
    assert.equal(await readDisconnection(office), null);
    assert.deepEqual(readHome(workspace), left);
    const restored = page.events.filter(event => event.type === "chat.restored").flatMap(event => event.messages);
    assert.ok(
      restored.some(message => message.text === done),
      JSON.stringify(restored.map(message => message.text))
    );
    assert.equal(await askOffice(page, "disconnect news", HOME_COORDINATOR), describeNotConnected("news", ["blog"]));
  });
});

describe("an office home that starts again after its last repository was disconnected", () => {
  let office;
  let page;
  let left;

  /** Asks for `name`'s disconnect in the chat, says yes in the window and waits until the chat says it is out. */
  const disconnectFromChat = async name => {
    const { workspace } = office.place;
    assert.equal(await askOffice(page, `disconnect ${name}`, HOME_COORDINATOR), describeAskedDisconnect(name));
    const asked = await readDisconnection(office);
    assert.equal(asked.name, name);
    assert.equal((await acceptDisconnection(office, asked.id)).status, 202);
    await waitForMessage(page, describeDisconnected(name, readKept(workspace, name)));
  };

  before(async () => {
    office = await startOfficeHome();
    page = await openChat(office);
    await disconnectFromChat("shop");
    await disconnectFromChat("blog");
    left = readHome(office.place.workspace);
    page.leave();
    await office.stop();

    office = await startOfficeHome(office.place);
    page = await openChat(office);
  });

  after(async () => {
    page?.leave();
    await office?.stop();
  });

  it("starts with the home's own coordinator alone and the home as it was left", () => {
    const plan = readFloorPlan(page);

    assert.deepEqual(left.repositories, []);
    assert.deepEqual(readHome(office.place.workspace), left);
    assert.ok(!showsRepository(plan, "shop"), JSON.stringify(listRooms(plan)));
    assert.ok(!showsRepository(plan, "blog"), JSON.stringify(listRooms(plan)));
    assert.deepEqual(listAgents(plan), [HOME_COORDINATOR]);
  });

  it("still answers its owner's “disconnect shop”, says that none can be disconnected and opens no window", async () => {
    const had = countEvents(page, CHANGED);

    assert.equal(await askOffice(page, "disconnect shop", HOME_COORDINATOR), describeNotConnected("shop", []));
    await wait(QUIET_MS);
    assert.equal(countEvents(page, CHANGED), had);
    assert.equal(await readDisconnection(office), null);
  });
});

describe("an office home whose coordinator is still answering when the owner says yes", () => {
  /** A command, so that it reaches the coordinator even while the office can't see how much of the plan is used. */
  const HELD = "connect later";
  let office;
  let page;
  let otherPage;
  let pages;
  let workspace;
  let answers;
  let first;

  /** Waits until `file` is there, and looks once more after the limit, as the chat does. */
  const waitForFile = async file => {
    const deadline = Date.now() + ANSWER_LIMIT_MS;
    while (!existsSync(file)) {
      if (Date.now() >= deadline) {
        assert.ok(existsSync(file), `${file} didn't come within ${ANSWER_LIMIT_MS} ms`);
      }
      await wait(POLL_MS);
    }
  };

  /** Writes “connect later” at the owner's desk and waits until the coordinator holds its answer to it back. */
  const holdAnswer = async () => {
    rmSync(answers.heldFile, { force: true });
    rmSync(answers.releaseFile, { force: true });
    assert.equal((await page.write(HELD)).status, 202);
    await waitForFile(answers.heldFile);
  };

  const releaseAnswer = () => writeFileSync(answers.releaseFile, "");

  const countHeard = open => open.messages().filter(message => message.text === describeHeard(HELD)).length;

  /** Asks for shop's disconnect in the chat, has the coordinator hold an answer and says yes in the window. */
  const acceptWhileAnswering = async () => {
    assert.equal(await askOffice(page, "disconnect shop", HOME_COORDINATOR), describeAskedDisconnect("shop"));
    const asked = await readDisconnection(office);
    assert.equal(asked.state, "asked");
    await holdAnswer();
    const had = countWindowChanges(pages);

    assert.equal((await acceptDisconnection(office, asked.id)).status, 202);
    await waitForWindowChange(pages, had);

    return waitForDisconnection(office, shown => shown?.state === "stopping");
  };

  before(async () => {
    office = await startOfficeHome(prepareOfficeHome({ holdsAnswers: true }));
    ({ workspace, answers } = office.place);
    page = await openChat(office);
    otherPage = await openChat(office);
    pages = [page, otherPage];
    first = readHome(workspace);
  });

  after(async () => {
    if (answers) {
      releaseAnswer();
    }
    page?.leave();
    otherPage?.leave();
    await office?.stop();
  });

  it("waits on yes until the coordinator's answer is whole, and moves nothing meanwhile", async () => {
    const waiting = await acceptWhileAnswering();
    await wait(QUIET_MS);

    assert.equal(waiting.name, "shop");
    assert.equal(waiting.runningAgents, 0);
    assert.equal((await readDisconnection(office))?.state, "stopping");
    assert.deepEqual(readHome(workspace), first);
    assert.ok(showsRepository(readFloorPlan(page), "shop"));
    assert.ok(showsRepository(readFloorPlan(otherPage), "shop"));
    assert.equal(countHeard(page), 0);
  });

  it("calls the disconnect off during the wait: the window closes on both pages and shop stays as it was", async () => {
    const waiting = await readDisconnection(office);
    const had = countWindowChanges(pages);

    assert.equal((await declineDisconnection(office, waiting.id)).status, 204);
    await waitForWindowChange(pages, had);
    await waitForDisconnection(office, shown => shown === null);

    assert.deepEqual(readHome(workspace), first);
    assert.ok(showsRepository(readFloorPlan(page), "shop"));
    assert.ok(showsRepository(readFloorPlan(otherPage), "shop"));
  });

  it("still gives the owner the answer it held after the call off, and takes nothing out later", async () => {
    const done = describeDisconnected("shop", readKept(workspace, "shop"));

    releaseAnswer();
    const heard = await waitForMessage(page, describeHeard(HELD));
    await wait(QUIET_MS);

    assert.equal(heard.actorId, HOME_COORDINATOR);
    assert.equal(await readDisconnection(office), null);
    assert.deepEqual(readHome(workspace), first);
    assert.ok(showsRepository(readFloorPlan(page), "shop"));
    assert.ok(!page.messages().some(message => message.text === done));
  });

  it("takes shop out on a yes during an answer only once that answer came whole", async () => {
    const done = describeDisconnected("shop", readKept(workspace, "shop"));
    await acceptWhileAnswering();
    await wait(QUIET_MS);
    assert.equal((await readDisconnection(office))?.state, "stopping");
    assert.deepEqual(readHome(workspace), first);

    releaseAnswer();
    const plans = await Promise.all(pages.map(open => waitForFloorPlan(open, plan => !showsRepository(plan, "shop"))));
    await waitForMessage(page, done);
    const said = page.messages().map(message => message.text);

    assert.equal(countHeard(page), 2);
    assert.ok(said.lastIndexOf(describeHeard(HELD)) < said.indexOf(done), JSON.stringify(said));
    assert.equal(await readDisconnection(office), null);
    assert.equal(readHome(workspace).subject, "chore: disconnect shop");
    assert.deepEqual(readHome(workspace).repositories, ["blog"]);
    for (const plan of plans) {
      assert.ok(showsRepository(plan, "blog"));
    }
  });
});

describe("an office of one repository, where a disconnect is no command", () => {
  let office;
  let page;

  before(async () => {
    office = await startShopOffice();
    page = await openChat(office);
  });

  after(async () => {
    page?.leave();
    await office?.stop();
  });

  it("answers “disconnect shop” in the chat, opens no window and keeps its rooms", async () => {
    const plan = readFloorPlan(page);
    const had = countEvents(page, CHANGED);

    const answer = await askOffice(page, "disconnect shop", COORDINATOR);
    await wait(QUIET_MS);

    assert.ok(answer.length > 0);
    assert.ok(!answer.includes("A window on the office page"), answer);
    assert.equal(countEvents(page, CHANGED), had);
    assert.equal(await readDisconnection(office), null);
    assert.deepEqual(listRooms(readFloorPlan(page)), listRooms(plan));
  });
});
