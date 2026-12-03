import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { NestExpressApplication } from "@nestjs/platform-express";
import { Test } from "@nestjs/testing";
import request from "supertest";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { AppModule } from "../app.module";
import { configureOfficeApp } from "../configure-office-app";
import { OFFICE_HISTORY_DIRECTORY } from "../history/const";
import { START_AGENT_SESSION } from "../session/const";
import { FakeAgentSession } from "../session/testing/fake-agent-session";
import { TEST_WORKSPACE_ROOT } from "../testing/const";
import { OFFICE_DATA_DIRECTORY, WORKSPACE_ROOT } from "../workspace/const";

const PAGE_HTML = '<!doctype html><title>Agent office</title><div id="root"></div>';
const PAGE_SCRIPT = "console.info('office');";

describe("the office service serving the page", () => {
  let app: NestExpressApplication;

  beforeEach(async () => {
    const pageDirectory = mkdtempSync(join(tmpdir(), "office-page-"));
    mkdirSync(join(pageDirectory, "assets"));
    writeFileSync(join(pageDirectory, "index.html"), PAGE_HTML);
    writeFileSync(join(pageDirectory, "assets", "index.js"), PAGE_SCRIPT);

    const moduleRef = await Test.createTestingModule({ imports: [AppModule] })
      .overrideProvider(START_AGENT_SESSION)
      .useValue(new FakeAgentSession().start)
      .overrideProvider(OFFICE_HISTORY_DIRECTORY)
      .useValue(mkdtempSync(join(tmpdir(), "office-history-")))
      .overrideProvider(WORKSPACE_ROOT)
      .useValue(TEST_WORKSPACE_ROOT)
      .overrideProvider(OFFICE_DATA_DIRECTORY)
      .useValue(mkdtempSync(join(tmpdir(), "office-data-")))
      .compile();
    app = moduleRef.createNestApplication<NestExpressApplication>();
    configureOfficeApp(app, pageDirectory);
    await app.init();
  });

  afterEach(async () => {
    await app.close();
  });

  it("serves the page at the root without a sign-in", async () => {
    const response = await request(app.getHttpServer()).get("/").expect(200);

    expect(response.text).toBe(PAGE_HTML);
  });

  it("serves the page's files", async () => {
    const response = await request(app.getHttpServer()).get("/assets/index.js").expect(200);

    expect(response.text).toBe(PAGE_SCRIPT);
  });

  it("answers the page's own routes, such as the GitHub callback, with the page", async () => {
    const response = await request(app.getHttpServer()).get("/ooauth2/callback/github?code=x&state=y").expect(200);

    expect(response.text).toBe(PAGE_HTML);
  });

  it("keeps the API behind its sign-in and its own 404s", async () => {
    await request(app.getHttpServer()).get("/api/office/v1/floor-plan").expect(401);
    await request(app.getHttpServer()).get("/api/office/v1/no-such-route").expect(401);
  });

  it("refuses the page for a host that is not loopback", async () => {
    await request(app.getHttpServer()).get("/").set("Host", "attacker.example:3500").expect(403);
    await request(app.getHttpServer()).get("/assets/index.js").set("Host", "attacker.example:3500").expect(403);
  });
});
