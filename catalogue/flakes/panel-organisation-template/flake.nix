{
  description = "Boudoir character-construction template: panel-organisation-template";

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
        description = "Boudoir character-construction template: panel-organisation-template";
        family = "character-construction";
        format = "panel-organisation-template/1";
        license = "Apache-2.0";
        name = "panel-organisation-template";
        path = "catalogue/templates/panel-organisation-template.json";
        revision = "733f4998cb1fee511a8c39d352eddf155e21b37f0acfc6f1c24808736643e8d9";
        source = "tooling tranche T4, game-character-re-studies 20261204 (Owner tooling build-out 2026-12-04 19:07 PT)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-panel-organisation-template";
        src = ../../templates;
        installPhase = ''
          cp panel-organisation-template.json $out
        '';
      };
    };
}
