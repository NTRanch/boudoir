{
  description = "Boudoir expression template: fac-panel-subset-solenne";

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
        description = "Boudoir expression template: fac-panel-subset-solenne";
        family = "expression";
        format = "expression-adaptation/1";
        license = "Apache-2.0";
        name = "fac-panel-subset-solenne";
        path = "catalogue/templates/fac-panel-subset-solenne.json";
        revision = "77763f93e723789706da606cf39b6dbf8ca308baaaddf69a3f3dad19b2655093";
        source = "panel-completion cure";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fac-panel-subset-solenne";
        src = ../../templates;
        installPhase = ''
          cp fac-panel-subset-solenne.json $out
        '';
      };
    };
}
