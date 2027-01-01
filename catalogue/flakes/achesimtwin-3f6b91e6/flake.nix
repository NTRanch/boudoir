{
  description = "Boudoir haptics template: achesimtwin-3f6b91e6";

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
        description = "Boudoir haptics template: achesimtwin-3f6b91e6";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimtwin-3f6b91e6";
        path = "catalogue/templates/achesimtwin-3f6b91e6.json";
        revision = "c15d10788208c299f627fa336ac4f463612cd19c850e2e4e3ea95dcf338cd83b";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimtwin-3f6b91e6";
        src = ../../templates;
        installPhase = ''
          cp achesimtwin-3f6b91e6.json $out
        '';
      };
    };
}
