{
  description = "Boudoir haptics template: achesimuart-5a47c423";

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
        description = "Boudoir haptics template: achesimuart-5a47c423";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimuart-5a47c423";
        path = "catalogue/templates/achesimuart-5a47c423.json";
        revision = "eb807a5e6b4712d0988fef4739f09f934f1278a66ac2e09b71f947e6de6d549d";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimuart-5a47c423";
        src = ../../templates;
        installPhase = ''
          cp achesimuart-5a47c423.json $out
        '';
      };
    };
}
