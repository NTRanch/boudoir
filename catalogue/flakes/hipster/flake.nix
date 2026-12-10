{
  description = "Boudoir clothing template: hipster";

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
        description = "Boudoir clothing template: hipster";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "hipster";
        path = "catalogue/templates/hipster.json";
        revision = "d1b6c05696d7ae1cf239fa03fea9b73f7ed105d23b5d837f9dc3c1fea3325749";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-hipster";
        src = ../../templates;
        installPhase = ''
          cp hipster.json $out
        '';
      };
    };
}
