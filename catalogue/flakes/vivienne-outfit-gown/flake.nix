{
  description = "Boudoir clothing template: vivienne-outfit-gown";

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
        description = "Boudoir clothing template: vivienne-outfit-gown";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "vivienne-outfit-gown";
        path = "catalogue/templates/vivienne-outfit-gown.json";
        revision = "2e4f55d728237b2885ee4340dd633e3b85eb7df878c466b22c01bcdba9bf726c";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-vivienne-outfit-gown";
        src = ../../templates;
        installPhase = ''
          cp vivienne-outfit-gown.json $out
        '';
      };
    };
}
