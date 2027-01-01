{
  description = "Boudoir clothing template: high-waist-brief";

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
        description = "Boudoir clothing template: high-waist-brief";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "high-waist-brief";
        path = "catalogue/templates/high-waist-brief.json";
        revision = "0d981216168b42c8e35a77c3b38b1675620e4cd4c7a58783fbcf7d7c99750daf";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-high-waist-brief";
        src = ../../templates;
        installPhase = ''
          cp high-waist-brief.json $out
        '';
      };
    };
}
