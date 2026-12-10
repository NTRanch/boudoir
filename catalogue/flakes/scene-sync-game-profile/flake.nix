{
  description = "Boudoir haptics template: scene-sync-game-profile";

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
        description = "Boudoir haptics template: scene-sync-game-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "scene-sync-game-profile";
        path = "catalogue/templates/scene-sync-game-profile.json";
        revision = "aeef88f3bef3a04736821b15df562eb9d107aa9e76b126daca1bcdc0ebaacec1";
        source = "openble-ache alignment G3 — game-profile enrolment (ache repo examples/game-profiles)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-scene-sync-game-profile";
        src = ../../templates;
        installPhase = ''
          cp scene-sync-game-profile.json $out
        '';
      };
    };
}
