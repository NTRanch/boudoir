{
  description = "Boudoir clothing template: lana-hair-bob";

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
        description = "Boudoir clothing template: lana-hair-bob";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "lana-hair-bob";
        path = "catalogue/templates/lana-hair-bob.json";
        revision = "5ab6995a9addcc36716a5bc06c269a329dd9636e9188bd10639426315357337d";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lana-hair-bob";
        src = ../../templates;
        installPhase = ''
          cp lana-hair-bob.json $out
        '';
      };
    };
}
