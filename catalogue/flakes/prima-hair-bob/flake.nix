{
  description = "Boudoir clothing template: prima-hair-bob";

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
        description = "Boudoir clothing template: prima-hair-bob";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "prima-hair-bob";
        path = "catalogue/templates/prima-hair-bob.json";
        revision = "e115d453f85cf3fdffcb684b3f9d1b3decb3cf8d16f7036b7190db55966cef29";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-prima-hair-bob";
        src = ../../templates;
        installPhase = ''
          cp prima-hair-bob.json $out
        '';
      };
    };
}
