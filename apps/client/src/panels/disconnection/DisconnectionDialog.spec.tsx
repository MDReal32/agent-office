/** @vitest-environment happy-dom */
import type { RepositoryDisconnection } from "@agent-office/api";
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ASKED_DISCONNECTION } from "../../testing/asked-disconnection";
import { DisconnectionDialog } from "./DisconnectionDialog";

const STOPPING: RepositoryDisconnection = { ...ASKED_DISCONNECTION, state: "stopping" };
const DISCONNECTING: RepositoryDisconnection = { ...ASKED_DISCONNECTION, state: "disconnecting", runningAgents: 0 };
const FAILED: RepositoryDisconnection = {
  ...ASKED_DISCONNECTION,
  state: "failed",
  problem: "Git couldn't take blog out of the home: .gitmodules has changes that aren't staged."
};
const NOT_PUT_BACK =
  "git couldn't take it out. The office's log says why. Putting everything back stopped too: Permission denied (os error 13). Start the office again, which puts back the rest";

describe("DisconnectionDialog", () => {
  const onAccept = vi.fn<(id: string) => Promise<void>>();
  const onTurnDown = vi.fn<(id: string) => Promise<void>>();

  const show = (disconnection: RepositoryDisconnection, error: string | null = null) =>
    render(
      <DisconnectionDialog disconnection={disconnection} error={error} onAccept={onAccept} onTurnDown={onTurnDown} />
    );

  const findWindow = () => screen.getByRole<HTMLDialogElement>("dialog");

  const listButtons = () => screen.queryAllByRole("button").map(button => button.textContent);

  const readFact = (label: string) => screen.getByText(label).nextElementSibling?.textContent;

  const readEveryLine = () =>
    Array.from(findWindow().querySelectorAll("*"))
      .filter(element => element.childElementCount === 0)
      .map(element => element.textContent);

  const press = (label: string) => act(async () => fireEvent.click(screen.getByRole("button", { name: label })));

  const pressEscape = async () => {
    const cancel = new Event("cancel", { cancelable: true });
    await act(async () => fireEvent(findWindow(), cancel));

    return cancel;
  };

  beforeEach(() => {
    onAccept.mockReset().mockResolvedValue();
    onTurnDown.mockReset().mockResolvedValue();
  });

  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it("opens over the page, named by its title", () => {
    const showModal = vi.spyOn(HTMLDialogElement.prototype, "showModal");

    show(ASKED_DISCONNECTION);

    expect(showModal).toHaveBeenCalledOnce();
    expect(findWindow().open).toBe(true);
    expect(screen.getByRole("dialog", { name: "Disconnect this repository?" })).toBe(findWindow());
  });

  it("shows what the owner decides by, and what a yes does", () => {
    show(ASKED_DISCONNECTION);

    expect(screen.getByText("blog")).toBeDefined();
    expect(screen.getByRole("link", { name: "example-org/blog" }).getAttribute("href")).toBe(
      "https://github.com/example-org/blog"
    );
    expect(readFact("Unfinished features")).toBe("2");
    expect(readFact("Agents at work")).toBe("3");
    expect(readFact("Its folder is kept in")).toBe("/home/owner/office/.state/disconnected/blog");
    expect(screen.getAllByRole("listitem").map(warning => warning.textContent)).toEqual([
      "The agents at work will save and stop, and the repository's agents leave the office.",
      "Every program running in its folder is ended, also one you started there yourself."
    ]);
    expect(listButtons()).toEqual(["No", "Yes, disconnect it"]);
  });

  it("sends a yes for the request it shows", async () => {
    show(ASKED_DISCONNECTION);

    await press("Yes, disconnect it");

    expect(onAccept).toHaveBeenCalledExactlyOnceWith("request-1");
    expect(onTurnDown).not.toHaveBeenCalled();
  });

  it("sends a no for the request it shows", async () => {
    show(ASKED_DISCONNECTION);

    await press("No");

    expect(onTurnDown).toHaveBeenCalledExactlyOnceWith("request-1");
    expect(onAccept).not.toHaveBeenCalled();
  });

  it("counts Escape as a no and stays until the request is gone", async () => {
    show(ASKED_DISCONNECTION);

    const cancel = await pressEscape();

    expect(cancel.defaultPrevented).toBe(true);
    expect(onTurnDown).toHaveBeenCalledExactlyOnceWith("request-1");
    expect(onAccept).not.toHaveBeenCalled();
    expect(findWindow().open).toBe(true);
  });

  it("counts being closed by the browser as a no, and opens again", async () => {
    show(ASKED_DISCONNECTION);

    await act(async () => findWindow().close());

    expect(onTurnDown).toHaveBeenCalledExactlyOnceWith("request-1");
    expect(findWindow().open).toBe(true);
  });

  it("sends one answer at a time", async () => {
    let finish = () => {};
    onAccept.mockReturnValue(new Promise(resolve => (finish = resolve)));
    show(ASKED_DISCONNECTION);

    await press("Yes, disconnect it");
    await press("Yes, disconnect it");
    await press("No");
    await pressEscape();

    expect(onAccept).toHaveBeenCalledOnce();
    expect(onTurnDown).not.toHaveBeenCalled();

    await act(async () => finish());
    await press("No");

    expect(onTurnDown).toHaveBeenCalledOnce();
  });

  it("counts the agents it waits for, and can only be called off then", async () => {
    const { rerender } = show(STOPPING);

    expect(screen.getByRole("heading").textContent).toBe("Waiting for its agents…");
    expect(screen.getByRole("status").textContent).toBe("Waiting for 3 agents to save their work.");
    expect(listButtons()).toEqual(["Call it off"]);

    rerender(
      <DisconnectionDialog
        disconnection={{ ...STOPPING, runningAgents: 1 }}
        error={null}
        onAccept={onAccept}
        onTurnDown={onTurnDown}
      />
    );

    expect(screen.getByRole("status").textContent).toBe("Waiting for 1 agent to save its work.");

    await press("Call it off");

    expect(onTurnDown).toHaveBeenCalledExactlyOnceWith("request-1");
    expect(onAccept).not.toHaveBeenCalled();
  });

  it("says how many agents it waits for, and nothing of the home's files", () => {
    show(STOPPING);

    expect(readEveryLine()).toEqual([
      "Waiting for its agents…",
      "blog",
      "example-org/blog",
      "Waiting for 3 agents to save their work.",
      "Call it off"
    ]);
  });

  it("calls it off on Escape while the agents save", async () => {
    show(STOPPING);

    const cancel = await pressEscape();

    expect(cancel.defaultPrevented).toBe(true);
    expect(onTurnDown).toHaveBeenCalledExactlyOnceWith("request-1");
  });

  it("has nothing to press while the repository is taken out", () => {
    show(DISCONNECTING);

    expect(screen.getByRole("heading").textContent).toBe("Disconnecting…");
    expect(screen.getByRole("status").textContent).toBe(
      "The repository is being taken out of the office. This window closes when that is done."
    );
    expect(listButtons()).toEqual([]);
  });

  it("stays and sends nothing when it is left while the repository is taken out", async () => {
    show(DISCONNECTING);

    const cancel = await pressEscape();
    await act(async () => findWindow().close());

    expect(cancel.defaultPrevented).toBe(true);
    expect(findWindow().open).toBe(true);
    expect(onTurnDown).not.toHaveBeenCalled();
    expect(onAccept).not.toHaveBeenCalled();
  });

  it("shows why it failed, to try again or to close", async () => {
    show(FAILED);

    expect(screen.getByRole("heading").textContent).toBe("The disconnect failed");
    expect(screen.getByRole("alert").textContent).toBe(
      "Git couldn't take blog out of the home: .gitmodules has changes that aren't staged."
    );
    expect(listButtons()).toEqual(["Close", "Try again"]);

    await press("Try again");

    expect(onAccept).toHaveBeenCalledExactlyOnceWith("request-1");

    await press("Close");

    expect(onTurnDown).toHaveBeenCalledExactlyOnceWith("request-1");
  });

  it("adds no word of its own to a failure the office couldn't put back", () => {
    show({ ...FAILED, problem: NOT_PUT_BACK });

    expect(readEveryLine()).toEqual([
      "The disconnect failed",
      "blog",
      "example-org/blog",
      NOT_PUT_BACK,
      "Close",
      "Try again"
    ]);
  });

  it("shows why the office refused an answer", () => {
    show(STOPPING, "The repository is being taken out, which can't be called off.");

    expect(screen.getByRole("alert").textContent).toBe("The repository is being taken out, which can't be called off.");
  });
});
