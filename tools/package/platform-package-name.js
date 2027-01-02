import { CLI_PACKAGE_NAME } from "./constants.js";

export const platformPackageName = ({ os, cpu }) => `${CLI_PACKAGE_NAME}-${os}-${cpu}`;
