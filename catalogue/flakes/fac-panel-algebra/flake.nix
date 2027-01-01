{
  description = "Boudoir expression template: fac-panel-algebra";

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
        description = "Boudoir expression template: fac-panel-algebra";
        family = "expression";
        format = "expression-template/1";
        license = "Apache-2.0";
        name = "fac-panel-algebra";
        path = "catalogue/templates/fac-panel-algebra.json";
        revision = "87c46839cb88a0ef0f84397b1b29138d2c02bb19481305cfb4a9912ce5e51930";
        source = "panel-completion cure";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fac-panel-algebra";
        src = ../../templates;
        installPhase = ''
          cp fac-panel-algebra.json $out
        '';
      };
    };
}
