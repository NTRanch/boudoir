{
  description = "Boudoir clothing template: bra-bralette";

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
        description = "Boudoir clothing template: bra-bralette";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bra-bralette";
        path = "catalogue/templates/bra-bralette.json";
        revision = "4b248a3b6c3f9e6842def0ad80c42d2286b78b1c666d3d7b34895517d5a4a3d0";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bra-bralette";
        src = ../../templates;
        installPhase = ''
          cp bra-bralette.json $out
        '';
      };
    };
}
