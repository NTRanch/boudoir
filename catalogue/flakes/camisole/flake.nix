{
  description = "Boudoir clothing template: camisole";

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
        description = "Boudoir clothing template: camisole";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "camisole";
        path = "catalogue/templates/camisole.json";
        revision = "25f6330069626e93e4ce8bd486dbf1caa9018b376ceabc61d9e208c6c72da62a";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-camisole";
        src = ../../templates;
        installPhase = ''
          cp camisole.json $out
        '';
      };
    };
}
