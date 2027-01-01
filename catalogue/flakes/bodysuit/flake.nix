{
  description = "Boudoir clothing template: bodysuit";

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
        description = "Boudoir clothing template: bodysuit";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bodysuit";
        path = "catalogue/templates/bodysuit.json";
        revision = "9e17a56d5618055a06592a16a4a14319b0b335843a729e3d5ffb2103e853d852";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bodysuit";
        src = ../../templates;
        installPhase = ''
          cp bodysuit.json $out
        '';
      };
    };
}
