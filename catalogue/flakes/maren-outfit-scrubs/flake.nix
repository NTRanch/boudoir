{
  description = "Boudoir clothing template: maren-outfit-scrubs";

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
        description = "Boudoir clothing template: maren-outfit-scrubs";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "maren-outfit-scrubs";
        path = "catalogue/templates/maren-outfit-scrubs.json";
        revision = "be2a90c777fd7dd0a18125b727f479e6c38d600737bff26657b7f757372d1cdf";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-maren-outfit-scrubs";
        src = ../../templates;
        installPhase = ''
          cp maren-outfit-scrubs.json $out
        '';
      };
    };
}
