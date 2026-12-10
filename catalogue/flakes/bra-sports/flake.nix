{
  description = "Boudoir clothing template: bra-sports";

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
        description = "Boudoir clothing template: bra-sports";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-sports";
        path = "catalogue/templates/bra-sports.json";
        revision = "a8ac36b0f9c9f532799517e777d82c62fb70159cc808df9880dc61a86863a7bc";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-sports";
        src = ../../templates;
        installPhase = ''
          cp bra-sports.json $out
        '';
      };
    };
}
