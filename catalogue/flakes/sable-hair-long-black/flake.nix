{
  description = "Boudoir clothing template: sable-hair-long-black";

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
        description = "Boudoir clothing template: sable-hair-long-black";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "sable-hair-long-black";
        path = "catalogue/templates/sable-hair-long-black.json";
        revision = "6bc60984159880b9136384caa1a247fd5cb687a5cda546cee3c40a34e1e905cd";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-sable-hair-long-black";
        src = ../../templates;
        installPhase = ''
          cp sable-hair-long-black.json $out
        '';
      };
    };
}
