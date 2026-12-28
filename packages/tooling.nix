# Immutable scanner, rules and CA paths for a runner whose renderer is `docs`.
{
  pkgs,
  docs,
}:
let
  qualityRules = pkgs.callPackage ./quality-rules.nix { };
  semgrep = import ./semgrep.nix { inherit pkgs; };
in
pkgs.writeText "project-check-tools.json" (
  builtins.toJSON {
    version = 1;
    native_scan = true;
    rules = toString qualityRules;
    scanner = "${semgrep}/bin/semgrep";
    inherit docs;
    ca = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
  }
)
