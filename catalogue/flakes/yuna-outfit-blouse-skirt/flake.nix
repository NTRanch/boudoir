{
  description = "Boudoir clothing template: yuna-outfit-blouse-skirt";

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
        description = "Boudoir clothing template: yuna-outfit-blouse-skirt";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "yuna-outfit-blouse-skirt";
        path = "catalogue/templates/yuna-outfit-blouse-skirt.json";
        revision = "ac20f300ca09f86dd7d908eb7ed49b197ccbf91a5b44176c9432b6b0b2b14640";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-yuna-outfit-blouse-skirt";
        src = ../../templates;
        installPhase = ''
          cp yuna-outfit-blouse-skirt.json $out
        '';
      };
    };
}
