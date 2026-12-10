{
  description = "Boudoir clothing template: alma-hair-long-auburn";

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
        description = "Boudoir clothing template: alma-hair-long-auburn";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "alma-hair-long-auburn";
        path = "catalogue/templates/alma-hair-long-auburn.json";
        revision = "3fb6c3a61e4d01a4d60800da6b46ada748efcfeaec95add865fe0774d19c41f5";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-alma-hair-long-auburn";
        src = ../../templates;
        installPhase = ''
          cp alma-hair-long-auburn.json $out
        '';
      };
    };
}
