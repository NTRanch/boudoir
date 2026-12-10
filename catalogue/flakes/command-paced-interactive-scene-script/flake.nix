{
  description = "Boudoir game-pattern template: command-paced-interactive-scene-script";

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
        description = "Boudoir game-pattern template: command-paced-interactive-scene-script";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "command-paced-interactive-scene-script";
        path = "catalogue/templates/command-paced-interactive-scene-script.json";
        revision = "fff3fd2601a873e87b126426c8b62301b14eb1712a0974c9d7d381e611ac0213";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Sexual Void";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-command-paced-interactive-scene-script";
        src = ../../templates;
        installPhase = ''
          cp command-paced-interactive-scene-script.json $out
        '';
      };
    };
}
