{
  description = "Boudoir expression template: fac-panel-subset-wrenna";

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
        description = "Boudoir expression template: fac-panel-subset-wrenna";
        family = "expression";
        format = "expression-adaptation/1";
        license = "Apache-2.0";
        name = "fac-panel-subset-wrenna";
        path = "catalogue/templates/fac-panel-subset-wrenna.json";
        revision = "5c5c9866b59bf650117866b9caeff87f722822e0179e06e08ae3723181d64efd";
        source = "panel-completion cure";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fac-panel-subset-wrenna";
        src = ../../templates;
        installPhase = ''
          cp fac-panel-subset-wrenna.json $out
        '';
      };
    };
}
