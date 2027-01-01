{
  description = "Mind Fall - ardor build scaffold";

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
        description = "Mind Fall - ardor build scaffold";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "mind-fall-ardor-scaffold";
        path = "catalogue/templates/mind-fall-ardor-scaffold.json";
        revision = "0724a93c0ab1c7299807171c4d924daedf3612eae2dc7a655d25972c7b2d5751";
        source = "boudoir pipeline validation programme, RUN lane (Owner commission 2026-12-07; hybrid placement ruling, Owner, 2026-12-07)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-mind-fall-ardor-scaffold";
        src = ../../templates;
        installPhase = ''
          cp mind-fall-ardor-scaffold.json $out
        '';
      };
    };
}
