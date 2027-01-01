{
  description = "Boudoir haptics template: achesimmulti-87853284";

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
        description = "Boudoir haptics template: achesimmulti-87853284";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimmulti-87853284";
        path = "catalogue/templates/achesimmulti-87853284.json";
        revision = "366d357282db09b556aa649f417df452f44087a608daaf0a7c7a36f6d6690fc4";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimmulti-87853284";
        src = ../../templates;
        installPhase = ''
          cp achesimmulti-87853284.json $out
        '';
      };
    };
}
