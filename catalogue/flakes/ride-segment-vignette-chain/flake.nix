{
  description = "Boudoir game-pattern template: ride-segment-vignette-chain";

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
        description = "Boudoir game-pattern template: ride-segment-vignette-chain";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "ride-segment-vignette-chain";
        path = "catalogue/templates/ride-segment-vignette-chain.json";
        revision = "af97c05716a4321d7b2b8d2b35245167a84a1795b79645c7fc3691694747ca76";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Hitch Happens";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ride-segment-vignette-chain";
        src = ../../templates;
        installPhase = ''
          cp ride-segment-vignette-chain.json $out
        '';
      };
    };
}
