{
  description = "Boudoir clothing template: alma-outfit-cow-maid-dress";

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
        description = "Boudoir clothing template: alma-outfit-cow-maid-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "alma-outfit-cow-maid-dress";
        path = "catalogue/templates/alma-outfit-cow-maid-dress.json";
        revision = "2d3785e1d99a14b40fbaf4b3b6906908e4232bd07af4659386424aa51a2ae2f4";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-alma-outfit-cow-maid-dress";
        src = ../../templates;
        installPhase = ''
          cp alma-outfit-cow-maid-dress.json $out
        '';
      };
    };
}
