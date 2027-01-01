{
  description = "Boudoir haptics template: achesimcombinedstop-67606e2a";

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
        description = "Boudoir haptics template: achesimcombinedstop-67606e2a";
        family = "haptics";
        format = "ble-device-profile/2";
        license = "Apache-2.0";
        name = "achesimcombinedstop-67606e2a";
        path = "catalogue/templates/achesimcombinedstop-67606e2a.json";
        revision = "aa03d58f6de0c19e1e7d6342ea7f3e1228a9922b5a20cab8287dcd564488c27f";
        source = "generic-BLE T6 - device-profile structure revision (A1 combined-stop + derived-channel enrolment)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimcombinedstop-67606e2a";
        src = ../../templates;
        installPhase = ''
          cp achesimcombinedstop-67606e2a.json $out
        '';
      };
    };
}
