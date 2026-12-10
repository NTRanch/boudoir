{
  description = "Boudoir clothing template: valentina-outfit-home-dress";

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
        description = "Boudoir clothing template: valentina-outfit-home-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "valentina-outfit-home-dress";
        path = "catalogue/templates/valentina-outfit-home-dress.json";
        revision = "36ae699a222b20d923b2a8f59fdb603db6868d79ea35524a832a04ae2eff7e31";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-valentina-outfit-home-dress";
        src = ../../templates;
        installPhase = ''
          cp valentina-outfit-home-dress.json $out
        '';
      };
    };
}
