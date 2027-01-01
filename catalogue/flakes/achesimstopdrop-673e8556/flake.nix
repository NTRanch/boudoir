{
  description = "Boudoir haptics template: achesimstopdrop-673e8556";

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
        description = "Boudoir haptics template: achesimstopdrop-673e8556";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimstopdrop-673e8556";
        path = "catalogue/templates/achesimstopdrop-673e8556.json";
        revision = "23337c7b1ef7b8095c8fdb54aa1922cb617d4f88895a416f2d827aba205498f7";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimstopdrop-673e8556";
        src = ../../templates;
        installPhase = ''
          cp achesimstopdrop-673e8556.json $out
        '';
      };
    };
}
