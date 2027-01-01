{
  description = "Boudoir haptics template: vivienne-haptic-profile";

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
        description = "Boudoir haptics template: vivienne-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "vivienne-haptic-profile";
        path = "catalogue/templates/vivienne-haptic-profile.json";
        revision = "4d6f9d00ee7957a98a67d00cd3f54bdef3ea05a6a1760694683d86679a67345d";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-vivienne-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp vivienne-haptic-profile.json $out
        '';
      };
    };
}
