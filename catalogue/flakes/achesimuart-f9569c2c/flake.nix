{
  description = "Boudoir haptics template: achesimuart-f9569c2c";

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
        description = "Boudoir haptics template: achesimuart-f9569c2c";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimuart-f9569c2c";
        path = "catalogue/templates/achesimuart-f9569c2c.json";
        revision = "3d3418d0dd240760bed0b04879c37a0fc6e9db508c7b3654a4b0c2b439205a00";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimuart-f9569c2c";
        src = ../../templates;
        installPhase = ''
          cp achesimuart-f9569c2c.json $out
        '';
      };
    };
}
