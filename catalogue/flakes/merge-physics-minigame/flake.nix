{
  description = "Boudoir game-pattern template: merge-physics-minigame";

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
        description = "Boudoir game-pattern template: merge-physics-minigame";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "merge-physics-minigame";
        path = "catalogue/templates/merge-physics-minigame.json";
        revision = "7a175b998f62976757c44e8da67b31b8d3fa33ed173889e3abffcf0413f9b2a2";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Horny Suika: Wet Watermelon";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-merge-physics-minigame";
        src = ../../templates;
        installPhase = ''
          cp merge-physics-minigame.json $out
        '';
      };
    };
}
