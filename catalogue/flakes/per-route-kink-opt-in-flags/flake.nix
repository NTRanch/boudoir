{
  description = "Boudoir game-pattern template: per-route-kink-opt-in-flags";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      metadata = {
        copyrightHolder = "Nice Thoughts Ranch";
        description = "Boudoir game-pattern template: per-route-kink-opt-in-flags";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "per-route-kink-opt-in-flags";
        path = "catalogue/templates/per-route-kink-opt-in-flags.json";
        revision = "7910e66de644861c5a6603674b8a2296eb3e3d3519b4fe25d58391cdcd645750";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Burning Boundaries";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-per-route-kink-opt-in-flags";
        src = ../../templates;
        installPhase = ''
          cp per-route-kink-opt-in-flags.json $out
        '';
      };
    };
}
