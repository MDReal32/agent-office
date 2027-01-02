/** @vitest-environment happy-dom */
import type { RepositoryDisconnection } from "@agent-office/api";
import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { OfficeSessionKeeper } from "../../session/session-keeper";
import { ASKED_DISCONNECTION } from "../../testing/asked-disconnection";
import { useRepositoryDisconnection } from "./use-repository-disconnection";

const READ_URL = "/api/office/v1/disconnection";

describe("useRepositoryDisconnection", () => {
  const request = vi.fn<typeof fetch>();
  const superadmin = new OfficeSessionKeeper({ accessToken: "access-1", superadmin: true }, vi.fn());
  const change = {};

  const answerWith = (disconnection: RepositoryDisconnection | null) => {
    request.mockImplementation(async () => Response.json({ disconnection }));
  };

  const listRequests = () => request.mock.calls.map(([url, init]) => `${init?.method} ${url}`);

  beforeEach(() => {
    request.mockReset();
    vi.stubGlobal("fetch", request);
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it("reads the request for the superadmin, signed in as them", async () => {
    answerWith(ASKED_DISCONNECTION);

    const { result } = renderHook(() => useRepositoryDisconnection(superadmin, change));

    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));
    expect(listRequests()).toEqual([`GET ${READ_URL}`]);
    expect(new Headers(request.mock.calls[0][1]?.headers).get("Authorization")).toBe("Bearer access-1");
  });

  it("asks nothing for anybody else, who is shown no request", async () => {
    answerWith(ASKED_DISCONNECTION);

    for (const session of [{ accessToken: "access-2", superadmin: false }, { accessToken: "access-3" }]) {
      const keeper = new OfficeSessionKeeper(session, vi.fn());
      const { result } = renderHook(() => useRepositoryDisconnection(keeper, change));
      await act(async () => {});

      expect(result.current.disconnection).toBeNull();
    }
    expect(request).not.toHaveBeenCalled();
  });

  it("waits with reading until the office has said anything", async () => {
    answerWith(ASKED_DISCONNECTION);

    const { result } = renderHook(() => useRepositoryDisconnection(superadmin, null));
    await act(async () => {});

    expect(request).not.toHaveBeenCalled();
    expect(result.current.disconnection).toBeNull();
  });

  it("reads again whenever the office says the request changed, and not before", async () => {
    answerWith(ASKED_DISCONNECTION);
    const { result, rerender } = renderHook(({ change }) => useRepositoryDisconnection(superadmin, change), {
      initialProps: { change: {} }
    });
    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));
    const stopping: RepositoryDisconnection = { ...ASKED_DISCONNECTION, state: "stopping", runningAgents: 1 };
    answerWith(stopping);

    rerender({ change: {} });

    await waitFor(() => expect(result.current.disconnection).toEqual(stopping));
    expect(listRequests()).toEqual([`GET ${READ_URL}`, `GET ${READ_URL}`]);
  });

  it("says which change each reading was made for", async () => {
    answerWith(ASKED_DISCONNECTION);
    const first = {};
    const { result, rerender } = renderHook(({ change }) => useRepositoryDisconnection(superadmin, change), {
      initialProps: { change: first }
    });

    expect(result.current.readFor).toBeNull();
    await waitFor(() => expect(result.current.readFor).toBe(first));

    const second = {};
    rerender({ change: second });

    await waitFor(() => expect(result.current.readFor).toBe(second));
  });

  it("has no request left once the office has none", async () => {
    answerWith(ASKED_DISCONNECTION);
    const { result, rerender } = renderHook(({ change }) => useRepositoryDisconnection(superadmin, change), {
      initialProps: { change: {} }
    });
    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));
    answerWith(null);

    rerender({ change: {} });

    await waitFor(() => expect(result.current.disconnection).toBeNull());
  });

  it("keeps the newest reading when an older one is answered after it", async () => {
    const answers: ((response: Response) => void)[] = [];
    request.mockImplementation(() => new Promise<Response>(resolve => answers.push(resolve)));
    const older = {};
    const newer = {};
    const { result, rerender } = renderHook(({ change }) => useRepositoryDisconnection(superadmin, change), {
      initialProps: { change: older }
    });
    rerender({ change: newer });

    await act(async () => answers[1](Response.json({ disconnection: null })));
    await act(async () => answers[0](Response.json({ disconnection: ASKED_DISCONNECTION })));

    expect(result.current.disconnection).toBeNull();
    expect(result.current.readFor).toBe(newer);
  });

  it("sends a yes to the request's accept route, and says the office took it", async () => {
    answerWith(ASKED_DISCONNECTION);
    const { result } = renderHook(() => useRepositoryDisconnection(superadmin, change));
    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));

    const taken = await act(() => result.current.accept("request-1"));

    expect(taken).toBe(true);
    expect(listRequests()).toEqual([`GET ${READ_URL}`, `POST ${READ_URL}/request-1/accept`]);
    expect(result.current.error).toBeNull();
  });

  it("sends a no by deleting the request, and says the office took it", async () => {
    answerWith(ASKED_DISCONNECTION);
    const { result } = renderHook(() => useRepositoryDisconnection(superadmin, change));
    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));
    request.mockImplementation(async () => new Response(null, { status: 204 }));

    const taken = await act(() => result.current.turnDown("request-1"));

    expect(taken).toBe(true);
    expect(listRequests()).toEqual([`GET ${READ_URL}`, `DELETE ${READ_URL}/request-1`]);
    expect(result.current.error).toBeNull();
  });

  it("shows the request as it was read, not as a yes was answered", async () => {
    answerWith(ASKED_DISCONNECTION);
    const { result } = renderHook(() => useRepositoryDisconnection(superadmin, change));
    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));
    answerWith({ ...ASKED_DISCONNECTION, state: "stopping" });

    await act(() => result.current.accept("request-1"));

    expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION);
  });

  it("says why the office refused an answer, until the next one is sent", async () => {
    answerWith(ASKED_DISCONNECTION);
    const { result } = renderHook(() => useRepositoryDisconnection(superadmin, change));
    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));
    request.mockImplementation(async () =>
      Response.json({ message: "The repository is being taken out, which can't be called off." }, { status: 409 })
    );

    const taken = await act(() => result.current.turnDown("request-1"));

    expect(taken).toBe(false);
    expect(result.current.error).toBe("The repository is being taken out, which can't be called off.");
    expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION);

    request.mockImplementation(async () => new Response(null, { status: 204 }));
    await act(() => result.current.turnDown("request-1"));

    expect(result.current.error).toBeNull();
  });

  it("says that an answer didn't reach the office", async () => {
    answerWith(ASKED_DISCONNECTION);
    const { result } = renderHook(() => useRepositoryDisconnection(superadmin, change));
    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));
    request.mockRejectedValue(new TypeError("Failed to fetch"));

    const taken = await act(() => result.current.accept("request-1"));

    expect(taken).toBe(false);
    expect(result.current.error).toBe("Failed to fetch");
  });

  it("says for which change the request couldn't be read, and no longer once it could", async () => {
    request.mockRejectedValue(new TypeError("Failed to fetch"));
    const failed = {};
    const { result, rerender } = renderHook(({ change }) => useRepositoryDisconnection(superadmin, change), {
      initialProps: { change: failed }
    });
    await waitFor(() => expect(result.current.error).toBe("Failed to fetch"));
    expect(result.current.disconnection).toBeNull();
    expect(result.current.readFor).toBe(failed);
    answerWith(ASKED_DISCONNECTION);

    rerender({ change: {} });

    await waitFor(() => expect(result.current.disconnection).toEqual(ASKED_DISCONNECTION));
    expect(result.current.error).toBeNull();
  });
});
