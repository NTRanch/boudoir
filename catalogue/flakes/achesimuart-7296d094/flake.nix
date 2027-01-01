{
  description = "Boudoir haptics template: achesimuart-7296d094";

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
        description = "Boudoir haptics template: achesimuart-7296d094";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimuart-7296d094";
        path = "catalogue/templates/achesimuart-7296d094.json";
        revision = "2812dffdc333687012e4b0ab331bb4e82685fddb28bebc370002e6423ac57b84";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimuart-7296d094";
        src = ../../templates;
        installPhase = ''
          cp achesimuart-7296d094.json $out
        '';
      };
    };
}
