# Absolute path of the native Semgrep command line. The engine selects it by
# program name, so the link skips the Python launcher of the semgrep package.
{ pkgs }:
let
  semgrep = import ./semgrep.nix { inherit pkgs; };
in
if semgrep ? semgrep-core then
  "${
    pkgs.linkFarm "project-check-scanner" { osemgrep = "${semgrep.semgrep-core}/bin/semgrep-core"; }
  }/osemgrep"
else
  "${semgrep}/bin/semgrep"
