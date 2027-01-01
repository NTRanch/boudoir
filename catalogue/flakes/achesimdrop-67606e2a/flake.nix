{
  description = "Boudoir haptics template: achesimdrop-67606e2a";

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
        description = "Boudoir haptics template: achesimdrop-67606e2a";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimdrop-67606e2a";
        path = "catalogue/templates/achesimdrop-67606e2a.json";
        revision = "3a371a229c7859293bfe7962e52762a89980fd61d3e851e86e3bc279c880769b";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimdrop-67606e2a";
        src = ../../templates;
        installPhase = ''
          cp achesimdrop-67606e2a.json $out
        '';
      };
    };
}
