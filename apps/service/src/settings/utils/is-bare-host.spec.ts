import { describe, expect, it } from "vitest";

import { isBareHost } from "./is-bare-host";

describe("isBareHost", () => {
  it.each(["github.com", "github.example.com", "github.example.com:8443"])("accepts %s", host => {
    expect(isBareHost(host)).toBe(true);
  });

  it.each(["https://github.com", "github.com/login", "user@github.com", "github.com?x=1", ""])("refuses %s", host => {
    expect(isBareHost(host)).toBe(false);
  });
});
