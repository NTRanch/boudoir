{
  description = "Boudoir game-pattern template: runtime-relationship-label-renaming";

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
        description = "Boudoir game-pattern template: runtime-relationship-label-renaming";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "runtime-relationship-label-renaming";
        path = "catalogue/templates/runtime-relationship-label-renaming.json";
        revision = "943dc3e2f501bf7c0a76ba495779e5c107faf62bb0a382e1846b85f5ac66c426";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Summer with Mia";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-runtime-relationship-label-renaming";
        src = ../../templates;
        installPhase = ''
          cp runtime-relationship-label-renaming.json $out
        '';
      };
    };
}
