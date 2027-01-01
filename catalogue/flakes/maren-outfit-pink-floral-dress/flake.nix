{
  description = "Boudoir clothing template: maren-outfit-pink-floral-dress";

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
        description = "Boudoir clothing template: maren-outfit-pink-floral-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "maren-outfit-pink-floral-dress";
        path = "catalogue/templates/maren-outfit-pink-floral-dress.json";
        revision = "83210dd63fbb7c387ce7d3b5d9841f538391bb9491f9acfa14041cdf9efba52b";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-maren-outfit-pink-floral-dress";
        src = ../../templates;
        installPhase = ''
          cp maren-outfit-pink-floral-dress.json $out
        '';
      };
    };
}
