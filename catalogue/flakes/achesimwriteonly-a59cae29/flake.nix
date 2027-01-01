{
  description = "Boudoir haptics template: achesimwriteonly-a59cae29";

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
        description = "Boudoir haptics template: achesimwriteonly-a59cae29";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimwriteonly-a59cae29";
        path = "catalogue/templates/achesimwriteonly-a59cae29.json";
        revision = "5d1d6dc369c2a858d56481424e3a390723f3cf5182f9d0b845c672e7bb3a77ef";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimwriteonly-a59cae29";
        src = ../../templates;
        installPhase = ''
          cp achesimwriteonly-a59cae29.json $out
        '';
      };
    };
}
