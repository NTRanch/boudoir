{
  description = "Boudoir interaction template: X";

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
        description = "Boudoir interaction template: X";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "X";
        path = "catalogue/templates/X.json";
        revision = "042a9fdc70760839307c4ca6aa96ba1a123dae0333e2c7142ccdcc894fca4157";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-X";
        src = ../../templates;
        installPhase = ''
          cp X.json $out
        '';
      };
    };
}
