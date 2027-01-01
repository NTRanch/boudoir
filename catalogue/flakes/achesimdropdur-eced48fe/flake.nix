{
  description = "Boudoir haptics template: achesimdropdur-eced48fe";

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
        description = "Boudoir haptics template: achesimdropdur-eced48fe";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimdropdur-eced48fe";
        path = "catalogue/templates/achesimdropdur-eced48fe.json";
        revision = "70297074c708e71f8384bcb0fb1681f11f46f8be49632442c3ad337b075e1bb4";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimdropdur-eced48fe";
        src = ../../templates;
        installPhase = ''
          cp achesimdropdur-eced48fe.json $out
        '';
      };
    };
}
