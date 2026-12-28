# Keep both developer entrypoints on the same nixpkgs toolchain.
{ pkgs }:
with pkgs;
[
  bashInteractive
  cargo
  clippy
  devenv
  git
  just
  nixVersions.latest
  nixfmt
  ruff
  rustc
  rustfmt
]
++ pkgs.lib.optional (pkgs.stdenv.hostPlatform.system == "x86_64-linux") pkgs.bazel_8
