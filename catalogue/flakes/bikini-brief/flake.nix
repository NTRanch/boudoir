{
  description = "Boudoir clothing template: bikini-brief";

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
        description = "Boudoir clothing template: bikini-brief";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "bikini-brief";
        path = "catalogue/templates/bikini-brief.json";
        revision = "cb4e5d77edebb2cf458e43eaaa2d1501439b58af838d325777b5a8369986e77b";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bikini-brief";
        src = ../../templates;
        installPhase = ''
          cp bikini-brief.json $out
        '';
      };
    };
}
