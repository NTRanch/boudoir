{
  description = "Boudoir clothing template: prima-outfit-ivory-blouse";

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
        description = "Boudoir clothing template: prima-outfit-ivory-blouse";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "prima-outfit-ivory-blouse";
        path = "catalogue/templates/prima-outfit-ivory-blouse.json";
        revision = "330785690f4455a8141ae69918ca9d14fd0f1546356c9cc6206b29ff2bfd8455";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-prima-outfit-ivory-blouse";
        src = ../../templates;
        installPhase = ''
          cp prima-outfit-ivory-blouse.json $out
        '';
      };
    };
}
