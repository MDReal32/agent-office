import { SETTING_OVERRIDE_VARIABLES } from "../../settings/const";

export const findSettingOverrides = (environment: NodeJS.ProcessEnv) =>
  Object.values(SETTING_OVERRIDE_VARIABLES).filter(variable => environment[variable]);
