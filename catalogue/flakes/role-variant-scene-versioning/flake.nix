{
  description = "Boudoir game-pattern template: role-variant-scene-versioning";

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
        description = "Boudoir game-pattern template: role-variant-scene-versioning";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "role-variant-scene-versioning";
        path = "catalogue/templates/role-variant-scene-versioning.json";
        revision = "efc589c2dcedc36d19c2bc03e0981c71566d34625b0ae55acac5f833abe55482";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Heatwave: Sam's Stay";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-role-variant-scene-versioning";
        src = ../../templates;
        installPhase = ''
          cp role-variant-scene-versioning.json $out
        '';
      };
    };
}
