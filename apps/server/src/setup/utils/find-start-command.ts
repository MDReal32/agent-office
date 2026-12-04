import { LOCAL_START_COMMAND, OFFICE_PACKAGE_NAME, START_COMMAND } from "../const";
import type { OfficePackage } from "../types/office-package";

export const findStartCommand = (officePackage: OfficePackage) =>
  officePackage.name === OFFICE_PACKAGE_NAME ? LOCAL_START_COMMAND : START_COMMAND;
