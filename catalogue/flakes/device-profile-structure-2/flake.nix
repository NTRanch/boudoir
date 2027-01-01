{
  description = "Boudoir haptics template: device-profile-structure-2";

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
        description = "Boudoir haptics template: device-profile-structure-2";
        family = "haptics";
        format = "ble-device-profile/2";
        license = "Apache-2.0";
        name = "device-profile-structure-2";
        path = "catalogue/templates/device-profile-structure-2.json";
        revision = "bb7f4f87503dfc52e66cf68922a8f7745c7569af685496dcd7d7648a84b0502e";
        source = "generic-BLE T6 - device-profile structure revision (A1 combined-stop + derived-channel enrolment)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-device-profile-structure-2";
        src = ../../templates;
        installPhase = ''
          cp device-profile-structure-2.json $out
        '';
      };
    };
}
