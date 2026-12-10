{
  description = "Boudoir game-pattern template: jigsaw-completion-scene-progression";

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
        description = "Boudoir game-pattern template: jigsaw-completion-scene-progression";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "jigsaw-completion-scene-progression";
        path = "catalogue/templates/jigsaw-completion-scene-progression.json";
        revision = "1d52413de485405dc8d9a5ec9c73de04e903f2ade3bb0d95acff2f1af689a70a";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Pieces of my Heart";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-jigsaw-completion-scene-progression";
        src = ../../templates;
        installPhase = ''
          cp jigsaw-completion-scene-progression.json $out
        '';
      };
    };
}
