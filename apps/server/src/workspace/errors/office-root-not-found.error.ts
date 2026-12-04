import { OFFICE_ROOT_MARKER } from "../const";

export class OfficeRootNotFoundError extends Error {
  constructor(startDirectory: string) {
    super(`no office root (a folder holding ${OFFICE_ROOT_MARKER}) above ${startDirectory}`);
    this.name = "OfficeRootNotFoundError";
  }
}
