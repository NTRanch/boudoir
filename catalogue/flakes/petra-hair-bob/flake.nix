{
  description = "Boudoir clothing template: petra-hair-bob";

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
        description = "Boudoir clothing template: petra-hair-bob";
        family = "clothing";
        format = "hair-template/1";
        license = "Apache-2.0";
        name = "petra-hair-bob";
        path = "catalogue/templates/petra-hair-bob.json";
        revision = "689ec2f696e5a661e1fdb67848f5f3d32630fe3b2074ee11f76f7122a080326d";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-petra-hair-bob";
        src = ../../templates;
        installPhase = ''
          cp petra-hair-bob.json $out
        '';
      };
    };
}
