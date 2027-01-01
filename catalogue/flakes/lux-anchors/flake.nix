{
  description = "Boudoir clothing-build template: lux-anchors";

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
        description = "Boudoir clothing-build template: lux-anchors";
        family = "clothing-build";
        format = "garment-anchors/1";
        license = "Apache-2.0";
        name = "lux-anchors";
        path = "catalogue/templates/lux-anchors.json";
        revision = "5096cf250dc03019d68ab5d4a2d38397a1599898c2a8dd0e86e4a121c25e2ea1";
        source = "G-W1 clothing foundry — Lux tranche garment-anchors/1 (design seam S-2)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lux-anchors";
        src = ../../templates;
        installPhase = ''
          cp lux-anchors.json $out
        '';
      };
    };
}
