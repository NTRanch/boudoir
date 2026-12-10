{
  description = "Boudoir clothing template: tights";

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
        description = "Boudoir clothing template: tights";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "tights";
        path = "catalogue/templates/tights.json";
        revision = "ef5063885477b11539fe1880d1019ce5283892b36e0a7fa7e81113c77d16b5e3";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-tights";
        src = ../../templates;
        installPhase = ''
          cp tights.json $out
        '';
      };
    };
}
