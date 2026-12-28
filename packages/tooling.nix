# Immutable scanner, rules and CA paths for a runner whose renderer is `docs`.
{
  pkgs,
  docs,
}:
let
  qualityRules = pkgs.callPackage ./quality-rules.nix { };
in
pkgs.writeText "project-check-tools.json" (
  builtins.toJSON {
    version = 1;
    native_scan = true;
    rules = toString qualityRules;
    scanner = import ./scanner.nix { inherit pkgs; };
    inherit docs;
    ca = "${pkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
  }
)
