{
  description = "Boudoir interaction template: L-13";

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
        description = "Boudoir interaction template: L-13";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-13";
        path = "catalogue/templates/L-13.json";
        revision = "1601078b5edbca6aab8234a826858e8dd56452df6a34f61c99dfd9ea0ed56a53";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-13";
        src = ../../templates;
        installPhase = ''
          cp L-13.json $out
        '';
      };
    };
}
