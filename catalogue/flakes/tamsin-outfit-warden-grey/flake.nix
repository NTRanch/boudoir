{
  description = "Boudoir clothing template: tamsin-outfit-warden-grey";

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
        description = "Boudoir clothing template: tamsin-outfit-warden-grey";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "tamsin-outfit-warden-grey";
        path = "catalogue/templates/tamsin-outfit-warden-grey.json";
        revision = "6a98bdb8ff013a78cc020415de766aa8d6378ee691ad1ae5ad4f365c1cdcea3d";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-tamsin-outfit-warden-grey";
        src = ../../templates;
        installPhase = ''
          cp tamsin-outfit-warden-grey.json $out
        '';
      };
    };
}
