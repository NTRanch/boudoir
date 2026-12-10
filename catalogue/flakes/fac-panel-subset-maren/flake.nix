{
  description = "Boudoir expression template: fac-panel-subset-maren";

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
        description = "Boudoir expression template: fac-panel-subset-maren";
        family = "expression";
        format = "expression-adaptation/1";
        license = "Apache-2.0";
        name = "fac-panel-subset-maren";
        path = "catalogue/templates/fac-panel-subset-maren.json";
        revision = "a750a1f10481edf1d0c4c1dd8c454eb3b18681b3e6d792848768609fa65820fb";
        source = "panel-completion cure";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fac-panel-subset-maren";
        src = ../../templates;
        installPhase = ''
          cp fac-panel-subset-maren.json $out
        '';
      };
    };
}
