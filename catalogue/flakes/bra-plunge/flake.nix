{
  description = "Boudoir clothing template: bra-plunge";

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
        description = "Boudoir clothing template: bra-plunge";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-plunge";
        path = "catalogue/templates/bra-plunge.json";
        revision = "08f0eeed59ac37df2da54a192cf6040899b5f0d7c126e82ac014a3d2c7870715";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-plunge";
        src = ../../templates;
        installPhase = ''
          cp bra-plunge.json $out
        '';
      };
    };
}
