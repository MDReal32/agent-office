import type { HelmetOptions } from "helmet";

export const REQUEST_ID_HEADER = "x-request-id";

export const REQUEST_ID_PATTERN = /^[\w.-]{8,128}$/;

/**
 * Only the `X-*` response headers are switched on. Everything else helmet ships is explicitly
 * off: transport and isolation policies (CSP, HSTS, COOP, COEP, CORP) belong to whatever serves
 * the page and terminates TLS rather than to the API.
 */
export const HELMET_X_HEADERS_OPTIONS = {
  contentSecurityPolicy: false,
  crossOriginEmbedderPolicy: false,
  crossOriginOpenerPolicy: false,
  crossOriginResourcePolicy: false,
  originAgentCluster: false,
  referrerPolicy: false,
  strictTransportSecurity: false,
  xContentTypeOptions: true,
  xDnsPrefetchControl: { allow: false },
  xDownloadOptions: false,
  xFrameOptions: { action: "deny" },
  xPermittedCrossDomainPolicies: { permittedPolicies: "none" },
  xPoweredBy: false,
  xXssProtection: true
} satisfies HelmetOptions;
