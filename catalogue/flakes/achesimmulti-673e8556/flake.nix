{
  description = "Boudoir haptics template: achesimmulti-673e8556";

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
        description = "Boudoir haptics template: achesimmulti-673e8556";
        family = "haptics";
        format = "ble-device-profile/2";
        license = "Apache-2.0";
        name = "achesimmulti-673e8556";
        path = "catalogue/templates/achesimmulti-673e8556.json";
        revision = "78ac5264171714e7df7eb339548c203d78af17ef9331fa9b079ae3e4b10bf54c";
        source = "generic-BLE T6 - device-profile structure revision (A1 combined-stop + derived-channel enrolment)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimmulti-673e8556";
        src = ../../templates;
        installPhase = ''
          cp achesimmulti-673e8556.json $out
        '';
      };
    };
}
