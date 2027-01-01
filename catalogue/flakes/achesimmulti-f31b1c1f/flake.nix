{
  description = "Boudoir haptics template: achesimmulti-f31b1c1f";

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
        description = "Boudoir haptics template: achesimmulti-f31b1c1f";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimmulti-f31b1c1f";
        path = "catalogue/templates/achesimmulti-f31b1c1f.json";
        revision = "45561ef3e2bec7cb811b6085922c479a7496eb1923bd3cb85aad21861bb670ab";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimmulti-f31b1c1f";
        src = ../../templates;
        installPhase = ''
          cp achesimmulti-f31b1c1f.json $out
        '';
      };
    };
}
