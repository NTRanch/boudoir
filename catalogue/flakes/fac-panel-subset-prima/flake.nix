{
  description = "Boudoir expression template: fac-panel-subset-prima";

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
        description = "Boudoir expression template: fac-panel-subset-prima";
        family = "expression";
        format = "expression-adaptation/1";
        license = "Apache-2.0";
        name = "fac-panel-subset-prima";
        path = "catalogue/templates/fac-panel-subset-prima.json";
        revision = "4894b4fdda2623e2e39dd1a4f9054c89b418860ebc6ec4536fa45c431e1c00e6";
        source = "panel-completion cure";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fac-panel-subset-prima";
        src = ../../templates;
        installPhase = ''
          cp fac-panel-subset-prima.json $out
        '';
      };
    };
}
