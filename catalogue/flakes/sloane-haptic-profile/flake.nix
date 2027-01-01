{
  description = "Boudoir haptics template: sloane-haptic-profile";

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
        description = "Boudoir haptics template: sloane-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "sloane-haptic-profile";
        path = "catalogue/templates/sloane-haptic-profile.json";
        revision = "4690984dff42ae17a2e1eec40c27dd0e93533819a482fe053973de2c1ff50b19";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-sloane-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp sloane-haptic-profile.json $out
        '';
      };
    };
}
