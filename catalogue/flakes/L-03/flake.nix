{
  description = "Boudoir interaction template: L-03";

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
        description = "Boudoir interaction template: L-03";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-03";
        path = "catalogue/templates/L-03.json";
        revision = "54eb122e4945582c2a69abe79e4c566e1a31f33aed5710017dcb4e415f05593c";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-03";
        src = ../../templates;
        installPhase = ''
          cp L-03.json $out
        '';
      };
    };
}
