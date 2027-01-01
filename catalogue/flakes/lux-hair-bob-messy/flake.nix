{
  description = "Boudoir clothing template: lux-hair-bob-messy";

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
        description = "Boudoir clothing template: lux-hair-bob-messy";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "lux-hair-bob-messy";
        path = "catalogue/templates/lux-hair-bob-messy.json";
        revision = "faedcce4b5a9c014accceb09472b81e85429a17efd2f144bcfbccef889ed8b0c";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lux-hair-bob-messy";
        src = ../../templates;
        installPhase = ''
          cp lux-hair-bob-messy.json $out
        '';
      };
    };
}
