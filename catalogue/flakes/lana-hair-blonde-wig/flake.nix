{
  description = "Boudoir clothing template: lana-hair-blonde-wig";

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
        description = "Boudoir clothing template: lana-hair-blonde-wig";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "lana-hair-blonde-wig";
        path = "catalogue/templates/lana-hair-blonde-wig.json";
        revision = "cea9263668847cf40616f4b61ff4290b8f13641016f9cd979cf4c024513deaf8";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lana-hair-blonde-wig";
        src = ../../templates;
        installPhase = ''
          cp lana-hair-blonde-wig.json $out
        '';
      };
    };
}
