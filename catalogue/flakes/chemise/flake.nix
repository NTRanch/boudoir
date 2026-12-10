{
  description = "Boudoir clothing template: chemise";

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
        description = "Boudoir clothing template: chemise";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "chemise";
        path = "catalogue/templates/chemise.json";
        revision = "d0e3c5bfcd47a114e93dbbd53d1b4be16b96471f1901fe8727ad301d02f32b40";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-chemise";
        src = ../../templates;
        installPhase = ''
          cp chemise.json $out
        '';
      };
    };
}
