{
  description = "Boudoir clothing template: solenne-hair-long-blonde";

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
        description = "Boudoir clothing template: solenne-hair-long-blonde";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "solenne-hair-long-blonde";
        path = "catalogue/templates/solenne-hair-long-blonde.json";
        revision = "34aa6ab836d71ae647e98b22d5ee49ddc1aea3c9c7b9cb1b4fd222d5a09cc284";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-solenne-hair-long-blonde";
        src = ../../templates;
        installPhase = ''
          cp solenne-hair-long-blonde.json $out
        '';
      };
    };
}
