{
  description = "Boudoir haptics template: device-profile-structure";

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
        description = "Boudoir haptics template: device-profile-structure";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "device-profile-structure";
        path = "catalogue/templates/device-profile-structure.json";
        revision = "09ec958f0c5b6b0a9dd6c6d652e89abfaab8d2506b4c5597cc9ac9d96a2be245";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-device-profile-structure";
        src = ../../templates;
        installPhase = ''
          cp device-profile-structure.json $out
        '';
      };
    };
}
