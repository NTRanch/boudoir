{
  description = "Boudoir clothing template: lux-outfit-teal-top-dark-skirt";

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
        description = "Boudoir clothing template: lux-outfit-teal-top-dark-skirt";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "lux-outfit-teal-top-dark-skirt";
        path = "catalogue/templates/lux-outfit-teal-top-dark-skirt.json";
        revision = "ca91b776030d648ac891a5fb0af1ed3dc094555b5131c50ba0209f1241f16558";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lux-outfit-teal-top-dark-skirt";
        src = ../../templates;
        installPhase = ''
          cp lux-outfit-teal-top-dark-skirt.json $out
        '';
      };
    };
}
