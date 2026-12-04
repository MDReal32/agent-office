import { LOOPBACK_HOSTNAMES } from "../const";

export const isLoopbackHostname = (hostname: string) => LOOPBACK_HOSTNAMES.includes(hostname);
