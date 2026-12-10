{
  description = "Boudoir game-pattern template: bounded-calendar-life-sim-skeleton";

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
        description = "Boudoir game-pattern template: bounded-calendar-life-sim-skeleton";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "bounded-calendar-life-sim-skeleton";
        path = "catalogue/templates/bounded-calendar-life-sim-skeleton.json";
        revision = "f75e97da96d13863bb44de045894058b982db1612f397f98d73dd1aa725c274a";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from INTERNS";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-bounded-calendar-life-sim-skeleton";
        src = ../../templates;
        installPhase = ''
          cp bounded-calendar-life-sim-skeleton.json $out
        '';
      };
    };
}
