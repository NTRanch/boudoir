{
  description = "Boudoir game-pattern template: pre-play-content-filter-toggles";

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
        description = "Boudoir game-pattern template: pre-play-content-filter-toggles";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "pre-play-content-filter-toggles";
        path = "catalogue/templates/pre-play-content-filter-toggles.json";
        revision = "62298abee2ae0840f1a87ae8a6ef3afa0dd604fd6d46cbcfe457476bf910559b";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Desert Stalker";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-pre-play-content-filter-toggles";
        src = ../../templates;
        installPhase = ''
          cp pre-play-content-filter-toggles.json $out
        '';
      };
    };
}
