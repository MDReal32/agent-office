/**
 * The machines the office runs on, named as Node names them, with the Rust target its executable is
 * built for. Linux's is linked statically, so it runs on any distribution.
 */
export const PLATFORMS = [
  { os: "darwin", cpu: "arm64", rustTarget: "aarch64-apple-darwin" },
  { os: "darwin", cpu: "x64", rustTarget: "x86_64-apple-darwin" },
  { os: "linux", cpu: "arm64", rustTarget: "aarch64-unknown-linux-musl" },
  { os: "linux", cpu: "x64", rustTarget: "x86_64-unknown-linux-musl" },
  { os: "win32", cpu: "x64", rustTarget: "x86_64-pc-windows-msvc" }
];
