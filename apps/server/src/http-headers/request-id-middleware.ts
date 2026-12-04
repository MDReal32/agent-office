import { randomUUID } from "node:crypto";

import type { RequestHandler } from "express";

import { REQUEST_ID_HEADER, REQUEST_ID_PATTERN } from "./const";

export const requestIdMiddleware: RequestHandler = (req, res, next) => {
  const inboundId = req.header(REQUEST_ID_HEADER);
  const requestId = inboundId && REQUEST_ID_PATTERN.test(inboundId) ? inboundId : randomUUID();

  req.headers[REQUEST_ID_HEADER] = requestId;
  res.setHeader(REQUEST_ID_HEADER, requestId);
  next();
};
