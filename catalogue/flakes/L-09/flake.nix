{
  description = "Boudoir interaction template: L-09";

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
        description = "Boudoir interaction template: L-09";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-09";
        path = "catalogue/templates/L-09.json";
        revision = "d600b6ee68f4ab9290f30f9a7750c728e5e344f9c35cdad56c0b78eb293f092e";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-09";
        src = ../../templates;
        installPhase = ''
          cp L-09.json $out
        '';
      };
    };
}
