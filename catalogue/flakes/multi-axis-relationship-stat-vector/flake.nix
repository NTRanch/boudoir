{
  description = "Boudoir game-pattern template: multi-axis-relationship-stat-vector";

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
        description = "Boudoir game-pattern template: multi-axis-relationship-stat-vector";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "multi-axis-relationship-stat-vector";
        path = "catalogue/templates/multi-axis-relationship-stat-vector.json";
        revision = "304f19ecddef536c9e63b1df678509a055df6456c6dab3161d3b9d22775d4566";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Maid Sisters' Service";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-multi-axis-relationship-stat-vector";
        src = ../../templates;
        installPhase = ''
          cp multi-axis-relationship-stat-vector.json $out
        '';
      };
    };
}
