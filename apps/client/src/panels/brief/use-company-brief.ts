import {
  BRIEF_ALL_STUDIES_ROUTE,
  BRIEF_ROUTE,
  BRIEF_STUDIES_ROUTE,
  type BriefAnswer,
  type BriefAnswers,
  type BriefEdit,
  type BriefOverview,
  type BriefStudyRequest,
  type BriefStudyScope
} from "@agent-office/api";
import { useCallback, useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestOffice } from "../../connection/request-office";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { addRepository } from "./add-repository";

/**
 * The picked repository's brief and its study, the first repository's until one is picked. It is read
 * again each time the panel opens and whenever `change`, the office's newest word that the briefs stand
 * differently, is another one.
 */
export const useCompanyBrief = (keeper: OfficeSessionKeeper, open: boolean, change: object | null) => {
  const [picked, setPicked] = useState<string | null>(null);
  const [loaded, setLoaded] = useState<BriefOverview | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  useEffect(() => {
    if (!open || !change) {
      return;
    }
    let replaced = false;
    const read = async () => {
      const response = await requestOffice(keeper, addRepository(BRIEF_ROUTE, picked));
      const overview: BriefOverview = await response.json();
      if (!replaced) {
        setLoaded(overview);
        setLoadError(null);
      }
    };
    read().catch(error => {
      if (!replaced) {
        setLoadError(describeError(error));
      }
    });
    return () => {
      replaced = true;
    };
  }, [keeper, open, change, picked]);

  const send = useCallback(
    async (route: string, method: string, body: BriefEdit | BriefAnswers | BriefStudyRequest) => {
      const response = await requestOffice(keeper, addRepository(route, picked), method, body);
      const overview: BriefOverview = await response.json();
      setLoaded(overview);
    },
    [keeper, picked]
  );

  const save = useCallback((edit: BriefEdit) => send(BRIEF_ROUTE, "PUT", edit), [send]);
  const study = useCallback((answers: BriefAnswer[]) => send(BRIEF_STUDIES_ROUTE, "POST", { answers }), [send]);
  const studyMany = useCallback((scope: BriefStudyScope) => send(BRIEF_ALL_STUDIES_ROUTE, "POST", { scope }), [send]);

  return {
    overview: picked === null || loaded?.repository === picked ? loaded : null,
    repositories: loaded?.repositories ?? [],
    repository: picked ?? loaded?.repository ?? null,
    loadError,
    pick: setPicked,
    save,
    study,
    studyMany
  };
};
