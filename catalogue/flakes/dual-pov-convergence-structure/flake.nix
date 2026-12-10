{
  description = "Boudoir game-pattern template: dual-pov-convergence-structure";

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
        description = "Boudoir game-pattern template: dual-pov-convergence-structure";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "dual-pov-convergence-structure";
        path = "catalogue/templates/dual-pov-convergence-structure.json";
        revision = "5861aab615967df01da56cd1918965f2ae767ebb1e34f0292f6731dae50f4a7e";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Fates: Determination";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-dual-pov-convergence-structure";
        src = ../../templates;
        installPhase = ''
          cp dual-pov-convergence-structure.json $out
        '';
      };
    };
}
