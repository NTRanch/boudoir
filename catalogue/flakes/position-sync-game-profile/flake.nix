{
  description = "Boudoir haptics template: position-sync-game-profile";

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
        description = "Boudoir haptics template: position-sync-game-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "position-sync-game-profile";
        path = "catalogue/templates/position-sync-game-profile.json";
        revision = "9e633af89abbb87e10858915bde7d29dac3dc1c8052584baba0cf1b606375db8";
        source = "openble-ache alignment G3 — game-profile enrolment (ache repo examples/game-profiles)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-position-sync-game-profile";
        src = ../../templates;
        installPhase = ''
          cp position-sync-game-profile.json $out
        '';
      };
    };
}
