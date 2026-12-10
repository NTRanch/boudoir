{
  description = "Boudoir clothing-build template: draft-constants";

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
        description = "Boudoir clothing-build template: draft-constants";
        family = "clothing-build";
        format = "draft-constants/1";
        license = "Apache-2.0";
        name = "draft-constants";
        path = "catalogue/templates/draft-constants.json";
        revision = "c675dbf3f488e79cb9f0782a31192818982fde9155b6d5625e42581c7698d74d";
        source = "G-W1 clothing foundry — torogao-garment-build draft-constants/1";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-draft-constants";
        src = ../../templates;
        installPhase = ''
          cp draft-constants.json $out
        '';
      };
    };
}
