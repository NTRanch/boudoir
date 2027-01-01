{
  description = "Boudoir game-pattern template: defeat-gated-scene-variants";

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
        description = "Boudoir game-pattern template: defeat-gated-scene-variants";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "defeat-gated-scene-variants";
        path = "catalogue/templates/defeat-gated-scene-variants.json";
        revision = "c87aa33e38e68fb5238c9c5301ccdc1ac473194a20831c83231937f1ef07ede0";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Goblin Dungeons";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-defeat-gated-scene-variants";
        src = ../../templates;
        installPhase = ''
          cp defeat-gated-scene-variants.json $out
        '';
      };
    };
}
