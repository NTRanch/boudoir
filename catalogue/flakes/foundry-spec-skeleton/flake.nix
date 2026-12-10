{
  description = "Boudoir character-spec template: foundry-spec-skeleton";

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
        description = "Boudoir character-spec template: foundry-spec-skeleton";
        family = "character-spec";
        format = "character-spec-template/1";
        license = "Apache-2.0";
        name = "foundry-spec-skeleton";
        path = "catalogue/templates/foundry-spec-skeleton.json";
        revision = "08f1dcb7af7fbba46f872ed99d20d6431b8fe7dd81877207eec70c4e8e702e76";
        source = "canon-gap tooling + fleet fill + spec minting";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-foundry-spec-skeleton";
        src = ../../templates;
        installPhase = ''
          cp foundry-spec-skeleton.json $out
        '';
      };
    };
}
