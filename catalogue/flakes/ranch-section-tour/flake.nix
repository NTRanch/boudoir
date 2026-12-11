{
  description = "Boudoir cookbook template: ranch-section-tour";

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
        description = "Boudoir cookbook template: ranch-section-tour";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "ranch-section-tour";
        path = "catalogue/templates/ranch-section-tour.json";
        revision = "61bea499b3649ce90edf983448678f44a3b5944cc9958df15ad183a55881efb7";
        source = "estate-authored (Mobbin section-tour commission, 2026-12-10)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (link-record; payload at templates/typescript/threejs/ranch-section-tour)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ranch-section-tour";
        src = ../../templates;
        installPhase = ''
          cp ranch-section-tour.json $out
        '';
      };
    };
}
