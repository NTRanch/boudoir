{
  description = "Boudoir character-construction template: character-construction";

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
        description = "Boudoir character-construction template: character-construction";
        family = "character-construction";
        format = "character-construction/1";
        license = "Apache-2.0";
        name = "character-construction";
        path = "catalogue/templates/character-construction.json";
        revision = "5352af9eb6f931c382ad33e1e53966cc7101d022d4262fd8fa6198d9c505487d";
        source = "tooling tranche T4, game-character-re-studies 20261204 (Owner tooling build-out 2026-12-04 19:07 PT)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-character-construction";
        src = ../../templates;
        installPhase = ''
          cp character-construction.json $out
        '';
      };
    };
}
