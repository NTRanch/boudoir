{
  description = "Boudoir clothing template: sloane-hair-long-black-wavy";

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
        description = "Boudoir clothing template: sloane-hair-long-black-wavy";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "sloane-hair-long-black-wavy";
        path = "catalogue/templates/sloane-hair-long-black-wavy.json";
        revision = "4341962a88870649a2c252d428831a941fcb1b86744f00613380885968cbb750";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-sloane-hair-long-black-wavy";
        src = ../../templates;
        installPhase = ''
          cp sloane-hair-long-black-wavy.json $out
        '';
      };
    };
}
