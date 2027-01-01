{
  description = "Boudoir clothing template: alma-outfit-cow-maid";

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
        description = "Boudoir clothing template: alma-outfit-cow-maid";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "alma-outfit-cow-maid";
        path = "catalogue/templates/alma-outfit-cow-maid.json";
        revision = "89af7bd0ea27b8d43a0fe9f310c8fb401ede305cab41640d3a76a0f063282c23";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-alma-outfit-cow-maid";
        src = ../../templates;
        installPhase = ''
          cp alma-outfit-cow-maid.json $out
        '';
      };
    };
}
