{
  description = "Boudoir clothing template: shapewear-control-brief";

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
        description = "Boudoir clothing template: shapewear-control-brief";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "shapewear-control-brief";
        path = "catalogue/templates/shapewear-control-brief.json";
        revision = "d601f9b03159e4424e1f9aecf7075b1f11f9a737141927bda0e482fc50b1c29d";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-shapewear-control-brief";
        src = ../../templates;
        installPhase = ''
          cp shapewear-control-brief.json $out
        '';
      };
    };
}
