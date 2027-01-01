{
  description = "Boudoir haptics template: achesimmulti-aaf78f23";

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
        description = "Boudoir haptics template: achesimmulti-aaf78f23";
        family = "haptics";
        format = "ble-device-profile/2";
        license = "Apache-2.0";
        name = "achesimmulti-aaf78f23";
        path = "catalogue/templates/achesimmulti-aaf78f23.json";
        revision = "01f1a2d3d112b3048562f2df726d7a77722d6a487d34f3ff9c49eae0bf895c00";
        source = "generic-BLE T6 - device-profile structure revision (A1 combined-stop + derived-channel enrolment)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimmulti-aaf78f23";
        src = ../../templates;
        installPhase = ''
          cp achesimmulti-aaf78f23.json $out
        '';
      };
    };
}
