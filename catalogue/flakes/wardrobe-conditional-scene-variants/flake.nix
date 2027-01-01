{
  description = "Boudoir game-pattern template: wardrobe-conditional-scene-variants";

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
        description = "Boudoir game-pattern template: wardrobe-conditional-scene-variants";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "wardrobe-conditional-scene-variants";
        path = "catalogue/templates/wardrobe-conditional-scene-variants.json";
        revision = "5efe60b1edf5edf8f458e4a4bb9974a75e54489d7afacf60e86f075ec7ffd0dd";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Pocket Waifu Rekindled";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-wardrobe-conditional-scene-variants";
        src = ../../templates;
        installPhase = ''
          cp wardrobe-conditional-scene-variants.json $out
        '';
      };
    };
}
