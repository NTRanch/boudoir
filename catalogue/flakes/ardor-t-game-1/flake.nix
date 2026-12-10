{
  description = "T-GAME-1 — Deterministic Selftest (ardor scaffold)";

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
        description = "T-GAME-1 — Deterministic Selftest (ardor scaffold)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "ardor-t-game-1";
        path = "catalogue/templates/ardor-t-game-1.json";
        revision = "da35d2cca0d77efd01e0b1180b96694da0593abd8ac147dbfdb513c9a3666996";
        source = "Harness Programme Phase 3 lane A (boudoir) — TEMPLATE-SPEC §§5/7 enrolment, 20261207";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ardor-t-game-1";
        src = ../../templates;
        installPhase = ''
          cp ardor-t-game-1.json $out
        '';
      };
    };
}
