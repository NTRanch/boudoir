{
  description = "Boudoir haptics template: achesimmulti-eced48fe";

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
        description = "Boudoir haptics template: achesimmulti-eced48fe";
        family = "haptics";
        format = "ble-device-profile/2";
        license = "Apache-2.0";
        name = "achesimmulti-eced48fe";
        path = "catalogue/templates/achesimmulti-eced48fe.json";
        revision = "fe9cbe2c9b02bf95d920f73e2d71bf11dea22f621c36a2d2fd0735cf5ccc3864";
        source = "generic-BLE T6 - device-profile structure revision (A1 combined-stop + derived-channel enrolment)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimmulti-eced48fe";
        src = ../../templates;
        installPhase = ''
          cp achesimmulti-eced48fe.json $out
        '';
      };
    };
}
