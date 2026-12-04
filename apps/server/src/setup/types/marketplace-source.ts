export type MarketplaceSource =
  | { source: "npm"; package: string; version: string }
  | { source: "directory"; path: string };
