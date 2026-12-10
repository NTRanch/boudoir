{
  description = "Boudoir haptics template: cordelia-haptic-profile";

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
        description = "Boudoir haptics template: cordelia-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "cordelia-haptic-profile";
        path = "catalogue/templates/cordelia-haptic-profile.json";
        revision = "a13cbaa4a775d052bd374f78cbd60299b9eb27b0e0107ed650ef66e6d2ecb885";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-cordelia-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp cordelia-haptic-profile.json $out
        '';
      };
    };
}
