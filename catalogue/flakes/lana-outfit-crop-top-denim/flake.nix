{
  description = "Boudoir clothing template: lana-outfit-crop-top-denim";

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
        description = "Boudoir clothing template: lana-outfit-crop-top-denim";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "lana-outfit-crop-top-denim";
        path = "catalogue/templates/lana-outfit-crop-top-denim.json";
        revision = "81d7acd86409aab87e19b6e255951c986aa8467ba46ccf01382ad1eb28b5c983";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lana-outfit-crop-top-denim";
        src = ../../templates;
        installPhase = ''
          cp lana-outfit-crop-top-denim.json $out
        '';
      };
    };
}
