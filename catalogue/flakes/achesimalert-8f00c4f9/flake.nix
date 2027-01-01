{
  description = "Boudoir haptics template: achesimalert-8f00c4f9";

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
        description = "Boudoir haptics template: achesimalert-8f00c4f9";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimalert-8f00c4f9";
        path = "catalogue/templates/achesimalert-8f00c4f9.json";
        revision = "30328a03bdcf4f1d5cbcb4a257740d2e3ed23ecc325c22069f54a5426e96a4e7";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimalert-8f00c4f9";
        src = ../../templates;
        installPhase = ''
          cp achesimalert-8f00c4f9.json $out
        '';
      };
    };
}
