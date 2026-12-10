{
  description = "Boudoir clothing template: boyshort";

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
        description = "Boudoir clothing template: boyshort";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "boyshort";
        path = "catalogue/templates/boyshort.json";
        revision = "7e4c07cba7b8460d8f4bbcb65a1f3bf2cad75af2fae1854951fc57a910e8c01e";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-boyshort";
        src = ../../templates;
        installPhase = ''
          cp boyshort.json $out
        '';
      };
    };
}
