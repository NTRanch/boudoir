{
  description = "Boudoir clothing template: tamsin-hair-long-wavy";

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
        description = "Boudoir clothing template: tamsin-hair-long-wavy";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "tamsin-hair-long-wavy";
        path = "catalogue/templates/tamsin-hair-long-wavy.json";
        revision = "25bec025538b1c23026540cb0eccc7a8128d14b2e63cda9e51391af1ad19b99d";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-tamsin-hair-long-wavy";
        src = ../../templates;
        installPhase = ''
          cp tamsin-hair-long-wavy.json $out
        '';
      };
    };
}
