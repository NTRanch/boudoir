{
  description = "Boudoir game-pattern template: service-task-satisfaction-gate";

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
        description = "Boudoir game-pattern template: service-task-satisfaction-gate";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "service-task-satisfaction-gate";
        path = "catalogue/templates/service-task-satisfaction-gate.json";
        revision = "699066559c385e536c0c95a306ec34060055c400767dbdae4260e26291ebbe9b";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Serial Tickler";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-service-task-satisfaction-gate";
        src = ../../templates;
        installPhase = ''
          cp service-task-satisfaction-gate.json $out
        '';
      };
    };
}
