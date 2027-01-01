{
  description = "Boudoir game-pattern template: day-night-availability-mood-matrix";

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
        description = "Boudoir game-pattern template: day-night-availability-mood-matrix";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "day-night-availability-mood-matrix";
        path = "catalogue/templates/day-night-availability-mood-matrix.json";
        revision = "faf73a54f5bb5d2c885ce50e04f5295cb5102c6a2b368f3ecbff5b35e4f4cbb2";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from SUPERS";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-day-night-availability-mood-matrix";
        src = ../../templates;
        installPhase = ''
          cp day-night-availability-mood-matrix.json $out
        '';
      };
    };
}
