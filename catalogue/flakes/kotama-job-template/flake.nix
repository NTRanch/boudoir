{
  description = "Boudoir kotama-style template: kotama-job-template";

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
        description = "Boudoir kotama-style template: kotama-job-template";
        family = "kotama-style";
        format = "kotama-job/1";
        license = "Apache-2.0";
        name = "kotama-job-template";
        path = "catalogue/templates/kotama-job-template.json";
        revision = "bc49a0172cb735f4eb13eeb29f576f1218e3c1ea21765e319363933aa50c35a5";
        source = "local-kotama-style pipeline (Kotama-style register stage of local-character-art-production)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-kotama-job-template";
        src = ../../templates;
        installPhase = ''
          cp kotama-job-template.json $out
        '';
      };
    };
}
