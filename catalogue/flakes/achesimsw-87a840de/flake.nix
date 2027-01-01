{
  description = "Boudoir haptics template: achesimsw-87a840de";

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
        description = "Boudoir haptics template: achesimsw-87a840de";
        family = "haptics";
        format = "ble-device-profile/1";
        license = "Apache-2.0";
        name = "achesimsw-87a840de";
        path = "catalogue/templates/achesimsw-87a840de.json";
        revision = "3850fb65ae096747f2a5fd0529ec388ec17b919561b397b97e27d14c5f516193";
        source = "generic-BLE T5 - boudoir enrolment of wizard-frozen device profiles";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-achesimsw-87a840de";
        src = ../../templates;
        installPhase = ''
          cp achesimsw-87a840de.json $out
        '';
      };
    };
}
