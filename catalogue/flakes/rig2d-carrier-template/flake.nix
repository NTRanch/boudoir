{
  description = "Boudoir character-construction template: rig2d-carrier-template";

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
        description = "Boudoir character-construction template: rig2d-carrier-template";
        family = "character-construction";
        format = "rig2d-carrier-template/1";
        license = "Apache-2.0";
        name = "rig2d-carrier-template";
        path = "catalogue/templates/rig2d-carrier-template.json";
        revision = "6896e4cc2730281dc44cb4b18b3ae6bff35ff6c017e3520807870668d8f66d03";
        source = "tooling tranche T4, game-character-re-studies 20261204 (Owner tooling build-out 2026-12-04 19:07 PT)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-rig2d-carrier-template";
        src = ../../templates;
        installPhase = ''
          cp rig2d-carrier-template.json $out
        '';
      };
    };
}
