import { type AgentDraftAnswer, type AgentDraftRequest, ROSTER_ROUTE, type Room, type Roster } from "@agent-office/api";
import { useCallback, useEffect, useRef, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestOffice } from "../../connection/request-office";
import type { OfficeSessionKeeper } from "../../session/session-keeper";

/**
 * The workspace's rooms and agents, read again each time the editor opens, after each change this page
 * sends, and when another page's change brings `plannedRooms`, the floor plan's rooms, anew. `change`
 * rejects with the office's reason when it refuses one, which may be that the rooms and agents shown
 * here are no longer the saved ones, so they are read again then too.
 */
export const useRoster = (keeper: OfficeSessionKeeper, open: boolean, plannedRooms: Room[] | null) => {
  const readFor = useRef<Room[] | null | undefined>(undefined);
  const [roster, setRoster] = useState<Roster | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    const response = await requestOffice(keeper, ROSTER_ROUTE);
    const loaded: Roster = await response.json();
    setRoster(loaded);
  }, [keeper]);

  useEffect(() => {
    if (!open) {
      readFor.current = undefined;
      return;
    }
    if (readFor.current === plannedRooms) {
      return;
    }
    readFor.current = plannedRooms;
    setLoadError(null);
    reload().catch(error => setLoadError(describeError(error)));
  }, [reload, open, plannedRooms]);

  const change = useCallback(
    async (path: string, method: string, body?: unknown) => {
      try {
        await requestOffice(keeper, `${ROSTER_ROUTE}${path}`, method, body);
      } catch (refusal) {
        await reload().catch(error => setLoadError(describeError(error)));
        throw refusal;
      }
      await reload();
    },
    [keeper, reload]
  );

  const draftAgent = useCallback(
    async (request: AgentDraftRequest) => {
      const response = await requestOffice(keeper, `${ROSTER_ROUTE}/agent-drafts`, "POST", request);
      const answer: AgentDraftAnswer = await response.json();
      return answer;
    },
    [keeper]
  );

  return { roster, loadError, change, draftAgent };
};
