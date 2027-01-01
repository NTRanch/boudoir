{
  description = "Boudoir haptics template: achesimmulti-1403e296";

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
        description = "Boudoir haptics template: achesimmulti-1403e296";
        family = "haptics";
        format = "ble-device-profile/2";
        license = "Apache-2.0";
        name = "achesimmulti-1403e296";
        path = "catalogue/templates/achesimmulti-1403e296.json";
        revision = "e6bfbdd3bd5bb7f730b25b908ce5be546e7002a6c013eed7a60eaee9f163e40e";
        source = "generic-BLE T6 - device-profile structure revision (A1 combined-stop + derived-channel enrolment)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimmulti-1403e296";
        src = ../../templates;
        installPhase = ''
          cp achesimmulti-1403e296.json $out
        '';
      };
    };
}
