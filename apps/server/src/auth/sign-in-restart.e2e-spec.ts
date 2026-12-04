import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { NestExpressApplication } from "@nestjs/platform-express";
import { Test } from "@nestjs/testing";
import request from "supertest";
import { afterEach, describe, expect, it, vi } from "vitest";

import { AppModule } from "../app.module";
import { configureOfficeApp } from "../configure-office-app";
import { DATABASE_FILE, DATABASE_FILE_NAME, LEGACY_DATA_DIRECTORY } from "../database/const";
import { START_AGENT_SESSION } from "../session/const";
import { FakeAgentSession } from "../session/testing/fake-agent-session";
import { answerAsGithub } from "../testing/answer-as-github";
import { TEST_WORKSPACE_ROOT } from "../testing/const";
import { WORKSPACE_ROOT } from "../workspace/const";

const API = "/api/office/v1";

describe("restarting the office", () => {
  const apps: NestExpressApplication[] = [];

  const startOffice = async (databaseFile: string) => {
    const moduleRef = await Test.createTestingModule({ imports: [AppModule] })
      .overrideProvider(DATABASE_FILE)
      .useValue(databaseFile)
      .overrideProvider(LEGACY_DATA_DIRECTORY)
      .useValue(join(databaseFile, "..", "no-data"))
      .overrideProvider(START_AGENT_SESSION)
      .useValue(new FakeAgentSession().start)
      .overrideProvider(WORKSPACE_ROOT)
      .useValue(TEST_WORKSPACE_ROOT)
      .compile();
    const app = moduleRef.createNestApplication<NestExpressApplication>();
    configureOfficeApp(app);
    await app.init();
    apps.push(app);

    return app;
  };

  afterEach(async () => {
    await Promise.all(apps.splice(0).map(app => app.close()));
    vi.unstubAllGlobals();
  });

  it("keeps everyone signed in, and the superadmin, across a restart", async () => {
    vi.stubGlobal("fetch", vi.fn(answerAsGithub));
    const databaseFile = join(mkdtempSync(join(tmpdir(), "office-restart-")), DATABASE_FILE_NAME);
    const before = await startOffice(databaseFile);
    const started = await request(before.getHttpServer()).post(`${API}/auth/github/sign-ins`).send({}).expect(201);
    const signedIn = await request(before.getHttpServer())
      .post(`${API}/auth/github/token`)
      .send({ code: "member-code", state: started.body.state })
      .expect(200);
    await before.close();
    apps.splice(0);

    const after = await startOffice(databaseFile);

    await request(after.getHttpServer())
      .get(`${API}/roster`)
      .set("Authorization", `Bearer ${signedIn.body.accessToken}`)
      .expect(200);
    expect(signedIn.body.superadmin).toBe(true);
  });
});
