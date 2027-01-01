{
  description = "Boudoir haptics template: achesimcombinedstop-59640403";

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
        description = "Boudoir haptics template: achesimcombinedstop-59640403";
        family = "haptics";
        format = "ble-device-profile/2";
        license = "Apache-2.0";
        name = "achesimcombinedstop-59640403";
        path = "catalogue/templates/achesimcombinedstop-59640403.json";
        revision = "1edce0dd14c2a5bc6c1c30c03a30c3917c5c7e70b6c92e0ec6eba534dade3873";
        source = "generic-BLE T6 - device-profile structure revision (A1 combined-stop + derived-channel enrolment)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimcombinedstop-59640403";
        src = ../../templates;
        installPhase = ''
          cp achesimcombinedstop-59640403.json $out
        '';
      };
    };
}
