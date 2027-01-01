{
  description = "Boudoir expression template: fac-panel-subset-sloane";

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
        description = "Boudoir expression template: fac-panel-subset-sloane";
        family = "expression";
        format = "expression-adaptation/1";
        license = "Apache-2.0";
        name = "fac-panel-subset-sloane";
        path = "catalogue/templates/fac-panel-subset-sloane.json";
        revision = "eeedf4eb88e27badaad8cede19dc87e4593e1f8576fa34e61b19d5f35143b0fc";
        source = "panel-completion cure";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fac-panel-subset-sloane";
        src = ../../templates;
        installPhase = ''
          cp fac-panel-subset-sloane.json $out
        '';
      };
    };
}
