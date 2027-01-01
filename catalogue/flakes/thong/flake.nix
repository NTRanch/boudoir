{
  description = "Boudoir clothing template: thong";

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
        description = "Boudoir clothing template: thong";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "thong";
        path = "catalogue/templates/thong.json";
        revision = "95e981a63111d0c4f284b2423d180b1a54836610757b822b36ff4e15e58ee38d";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-thong";
        src = ../../templates;
        installPhase = ''
          cp thong.json $out
        '';
      };
    };
}
