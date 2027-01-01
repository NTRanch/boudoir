{
  description = "Boudoir game-pattern template: care-task-as-progression";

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
        description = "Boudoir game-pattern template: care-task-as-progression";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "care-task-as-progression";
        path = "catalogue/templates/care-task-as-progression.json";
        revision = "36d84d1b2894ee17d2bbbc7f7e57ea9cf04e9eeb9858db03285dc80f5d25c4ef";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Drag'n Wash";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-care-task-as-progression";
        src = ../../templates;
        installPhase = ''
          cp care-task-as-progression.json $out
        '';
      };
    };
}
