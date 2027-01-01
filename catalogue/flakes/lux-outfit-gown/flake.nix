{
  description = "Boudoir clothing template: lux-outfit-gown";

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
        description = "Boudoir clothing template: lux-outfit-gown";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "lux-outfit-gown";
        path = "catalogue/templates/lux-outfit-gown.json";
        revision = "6b6cee200d7c01db6259314b811f6312dfabdbcfb6a8ec4b833d99419deecdcf";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lux-outfit-gown";
        src = ../../templates;
        installPhase = ''
          cp lux-outfit-gown.json $out
        '';
      };
    };
}
