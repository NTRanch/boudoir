{
  description = "Boudoir game-pattern template: physically-manipulated-recipe-crafting";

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
        description = "Boudoir game-pattern template: physically-manipulated-recipe-crafting";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "physically-manipulated-recipe-crafting";
        path = "catalogue/templates/physically-manipulated-recipe-crafting.json";
        revision = "783f0abf33a5525832514095f4f24695aad0f751a9d5969418ec4d33851c61cc";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Part-Time Witch";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-physically-manipulated-recipe-crafting";
        src = ../../templates;
        installPhase = ''
          cp physically-manipulated-recipe-crafting.json $out
        '';
      };
    };
}
