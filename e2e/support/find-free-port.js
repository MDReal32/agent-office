import { createServer } from "node:net";

import { OWN_PORTS } from "./const.js";

const listenOn = port =>
  new Promise(resolve => {
    const server = createServer();
    server.once("error", () => resolve(undefined));
    server.listen(port, "127.0.0.1", () => {
      const { port: taken } = server.address();
      server.close(() => resolve(taken));
    });
  });

/**
 * A port nothing listens on. Where `PORT` is set, as it is for an agent of the office, only that port and the nine
 * after it are tried, since no other port is the agent's own.
 */
export const findFreePort = async () => {
  const first = Number(process.env.PORT);
  if (!first) {
    return listenOn(0);
  }
  for (let port = first; port < first + OWN_PORTS; port += 1) {
    if (await listenOn(port)) {
      return port;
    }
  }
  throw new Error(`No port from ${first} to ${first + OWN_PORTS - 1} is free`);
};
