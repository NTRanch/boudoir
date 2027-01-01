{
  description = "Boudoir expression template: fac-panel-subset-lana";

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
        description = "Boudoir expression template: fac-panel-subset-lana";
        family = "expression";
        format = "expression-adaptation/1";
        license = "Apache-2.0";
        name = "fac-panel-subset-lana";
        path = "catalogue/templates/fac-panel-subset-lana.json";
        revision = "abac4dac2b59de3c3a6f0eabb694c6c11c4f224d39b6e62669ffbec114effa0d";
        source = "panel-completion cure";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fac-panel-subset-lana";
        src = ../../templates;
        installPhase = ''
          cp fac-panel-subset-lana.json $out
        '';
      };
    };
}
