{
  description = "Boudoir game-pattern template: timed-instruction-overlay";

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
        description = "Boudoir game-pattern template: timed-instruction-overlay";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "timed-instruction-overlay";
        path = "catalogue/templates/timed-instruction-overlay.json";
        revision = "c210f7d3633fe215d1519568a412ad2cfebaca20f4e980b0eac976be7b1708ff";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Chubby Story";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-timed-instruction-overlay";
        src = ../../templates;
        installPhase = ''
          cp timed-instruction-overlay.json $out
        '';
      };
    };
}
