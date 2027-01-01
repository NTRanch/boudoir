{
  description = "Boudoir clothing template: bra-balconette";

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
        description = "Boudoir clothing template: bra-balconette";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-balconette";
        path = "catalogue/templates/bra-balconette.json";
        revision = "3517574fa3b512510cec1e7b1ef4d44ea389948a5585b4d03be4f171c8a5ee18";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-balconette";
        src = ../../templates;
        installPhase = ''
          cp bra-balconette.json $out
        '';
      };
    };
}
