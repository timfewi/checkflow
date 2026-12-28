# Plain variables, not a shellHook: the runner reads the devShell without hooks.
{ pkgs }:
let
  inherit (pkgs) lib stdenv;
in
lib.optionalAttrs (stdenv.hostPlatform.system == "x86_64-linux") {
  BAZEL_SH = lib.getExe pkgs.bash;
  CARGO_BAZEL_GENERATOR_SHA256 = "d694ad168dd9c634e7035bba4fc7f250940300eb7f28f2eae88853e9bd6c9259";
  # The static generator needs no FHS loader on NixOS.
  CARGO_BAZEL_GENERATOR_URL = "https://github.com/bazelbuild/rules_rust/releases/download/0.76.2/cargo-bazel-x86_64-unknown-linux-musl";
  PROJECT_CHECK_CARGO = "${pkgs.cargo}";
  PROJECT_CHECK_CLIPPY = "${pkgs.clippy}";
  PROJECT_CHECK_NATIVE_PATH = lib.makeBinPath [
    stdenv.cc
    pkgs.bash
    pkgs.coreutils
  ];
  PROJECT_CHECK_RUST = "${pkgs.rustc.unwrapped}";
  PROJECT_CHECK_RUSTFMT = "${pkgs.rustfmt}";
  PROJECT_CHECK_TEST_PATH = lib.makeBinPath [
    pkgs.bash
    pkgs.coreutils
    pkgs.findutils
    pkgs.gawk
    pkgs.git
    pkgs.gnugrep
    pkgs.gnused
  ];
}
