{
  description = "Boudoir haptics template: achesimsw-33fefe3a";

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
        description = "Boudoir haptics template: achesimsw-33fefe3a";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimsw-33fefe3a";
        path = "catalogue/templates/achesimsw-33fefe3a.json";
        revision = "36dbd21e493cd64046548efdc9be1d6700baf86d231f214890fadcc1f5316cab";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimsw-33fefe3a";
        src = ../../templates;
        installPhase = ''
          cp achesimsw-33fefe3a.json $out
        '';
      };
    };
}
