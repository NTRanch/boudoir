{
  description = "Boudoir clothing template: umbra-hair-undone";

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
        description = "Boudoir clothing template: umbra-hair-undone";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "umbra-hair-undone";
        path = "catalogue/templates/umbra-hair-undone.json";
        revision = "cf487298a1e9d525c817d7b12188d18011ab7c16fd73c77494ea6487bcb18f86";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-umbra-hair-undone";
        src = ../../templates;
        installPhase = ''
          cp umbra-hair-undone.json $out
        '';
      };
    };
}
