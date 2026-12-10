{
  description = "T-GAME-2 — Exported-Artefact + Hand-Surface Gate (ardor scaffold)";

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
        description = "T-GAME-2 — Exported-Artefact + Hand-Surface Gate (ardor scaffold)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "ardor-t-game-2";
        path = "catalogue/templates/ardor-t-game-2.json";
        revision = "d1ad303ed6711028b9a986a6a1023a2df5b110577cba4cd4dfb27742b3c9e992";
        source = "Harness Programme Phase 3 lane A (boudoir) — TEMPLATE-SPEC §§5/7 enrolment, 20261207";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ardor-t-game-2";
        src = ../../templates;
        installPhase = ''
          cp ardor-t-game-2.json $out
        '';
      };
    };
}
