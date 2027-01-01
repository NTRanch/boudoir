{
  description = "Boudoir haptics template: achesimtwin-3612ff62";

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
        description = "Boudoir haptics template: achesimtwin-3612ff62";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimtwin-3612ff62";
        path = "catalogue/templates/achesimtwin-3612ff62.json";
        revision = "ae660503e5069f69c320f9ed88bc481376a3af039fa7445c31400a4ae82fc42f";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimtwin-3612ff62";
        src = ../../templates;
        installPhase = ''
          cp achesimtwin-3612ff62.json $out
        '';
      };
    };
}
