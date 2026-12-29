# Copy the binaries so current_exe resolves this immutable package prefix, not
# the scanner-independent core. No environment override can replace the tools.
{ pkgs }:
let
  core = pkgs.callPackage ./project-check-core.nix { };
  tooling = import ./tooling.nix {
    inherit pkgs;
    docs = "${core}/bin/project-docs";
  };
in
pkgs.runCommand "checkflow-0.1.0"
  {
    meta.mainProgram = "checkflow";
  }
  ''
    mkdir -p "$out/bin" "$out/share/project-check"
    cp ${core}/bin/checkflow ${core}/bin/project-docs "$out/bin/"
    ln -s checkflow "$out/bin/project-check"
    ln -s ${tooling} "$out/share/project-check/tools.json"
  ''
