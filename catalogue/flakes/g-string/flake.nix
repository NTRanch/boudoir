{
  description = "Boudoir clothing template: g-string";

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
        description = "Boudoir clothing template: g-string";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "g-string";
        path = "catalogue/templates/g-string.json";
        revision = "cce94727e7602eae8dc2dc80ae091f17d80086165a0c2ccb5d28083b23a483d8";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-g-string";
        src = ../../templates;
        installPhase = ''
          cp g-string.json $out
        '';
      };
    };
}
