import {
  BRIEF_ROUTE,
  BRIEF_STUDIES_ROUTE,
  type BriefAnswer,
  type BriefAnswers,
  type BriefEdit,
  type BriefOverview
} from "@agent-office/api";
import { useCallback, useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestOffice } from "../../connection/request-office";
import type { OfficeSessionKeeper } from "../../session/session-keeper";

/**
 * The company brief and its study, read again each time the panel opens and whenever `change`, the
 * office's newest word that they stand differently, is another one.
 */
export const useCompanyBrief = (keeper: OfficeSessionKeeper, open: boolean, change: object | null) => {
  const [overview, setOverview] = useState<BriefOverview | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  useEffect(() => {
    if (!open || !change) {
      return;
    }
    let replaced = false;
    const read = async () => {
      const response = await requestOffice(keeper, BRIEF_ROUTE);
      const loaded: BriefOverview = await response.json();
      if (!replaced) {
        setOverview(loaded);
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
  }, [keeper, open, change]);

  const save = useCallback(
    async (edit: BriefEdit) => {
      const response = await requestOffice(keeper, BRIEF_ROUTE, "PUT", edit);
      const saved: BriefOverview = await response.json();
      setOverview(saved);
    },
    [keeper]
  );

  const study = useCallback(
    async (answers: BriefAnswer[]) => {
      const response = await requestOffice(keeper, BRIEF_STUDIES_ROUTE, "POST", { answers } satisfies BriefAnswers);
      const started: BriefOverview = await response.json();
      setOverview(started);
    },
    [keeper]
  );

  return { overview, loadError, save, study };
};
