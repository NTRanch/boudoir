{
  description = "Boudoir haptics template: damage-pulse-game-profile";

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
        description = "Boudoir haptics template: damage-pulse-game-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "damage-pulse-game-profile";
        path = "catalogue/templates/damage-pulse-game-profile.json";
        revision = "4a9f6c65ec39dae49e7fb92ffdd1268bafe15edc600cd101e8ecb986169f5154";
        source = "openble-ache alignment G3 — game-profile enrolment (ache repo examples/game-profiles)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-damage-pulse-game-profile";
        src = ../../templates;
        installPhase = ''
          cp damage-pulse-game-profile.json $out
        '';
      };
    };
}
