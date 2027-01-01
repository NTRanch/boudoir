{
  description = "Boudoir clothing template: bra-demi";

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
        description = "Boudoir clothing template: bra-demi";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-demi";
        path = "catalogue/templates/bra-demi.json";
        revision = "fa9b359ffffdcebcdc3d7407f498d3ec4dfe59718ff543c65e6be520adf01fd7";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-demi";
        src = ../../templates;
        installPhase = ''
          cp bra-demi.json $out
        '';
      };
    };
}
