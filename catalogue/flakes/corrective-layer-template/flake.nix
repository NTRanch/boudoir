{
  description = "Boudoir character-construction template: corrective-layer-template";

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
        description = "Boudoir character-construction template: corrective-layer-template";
        family = "character-construction";
        format = "corrective-layer-template/1";
        license = "Apache-2.0";
        name = "corrective-layer-template";
        path = "catalogue/templates/corrective-layer-template.json";
        revision = "b9181f877d5913edba0dc936fae9d983a11b510e24b42777ba927b5d7f48f799";
        source = "tooling tranche T4, game-character-re-studies 20261204 (Owner tooling build-out 2026-12-04 19:07 PT)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-corrective-layer-template";
        src = ../../templates;
        installPhase = ''
          cp corrective-layer-template.json $out
        '';
      };
    };
}
