{
  description = "Boudoir interaction template: INT-III";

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
        description = "Boudoir interaction template: INT-III";
        family = "interaction";
        format = "interaction-scene-template/1";
        license = "Apache-2.0";
        name = "INT-III";
        path = "catalogue/templates/INT-III.json";
        revision = "273dcc78c255fc23f807cdc1167f831862400755812d9373247ddcc250f92357";
        source = "MoonDeep interaction tranche 1";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-INT-III";
        src = ../../templates;
        installPhase = ''
          cp INT-III.json $out
        '';
      };
    };
}
