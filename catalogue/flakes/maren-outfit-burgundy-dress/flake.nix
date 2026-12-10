{
  description = "Boudoir clothing template: maren-outfit-burgundy-dress";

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
        description = "Boudoir clothing template: maren-outfit-burgundy-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "maren-outfit-burgundy-dress";
        path = "catalogue/templates/maren-outfit-burgundy-dress.json";
        revision = "b951ebc685d3366e0a526be8e9e0b76f8fe08f0aae602bb27740f5c133a097f7";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-maren-outfit-burgundy-dress";
        src = ../../templates;
        installPhase = ''
          cp maren-outfit-burgundy-dress.json $out
        '';
      };
    };
}
