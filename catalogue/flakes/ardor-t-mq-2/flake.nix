{
  description = "T-MQ-2 — Measured-Conformance Evaluator (ardor scaffold)";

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
        description = "T-MQ-2 — Measured-Conformance Evaluator (ardor scaffold)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "ardor-t-mq-2";
        path = "catalogue/templates/ardor-t-mq-2.json";
        revision = "e0d2afdb1d8cd881d31979f0c471f9e06aa8774d552b16c5fcacb04f40f0744d";
        source = "Harness Programme Phase 3 lane A (boudoir) — TEMPLATE-SPEC §§5/7 enrolment, 20261207";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ardor-t-mq-2";
        src = ../../templates;
        installPhase = ''
          cp ardor-t-mq-2.json $out
        '';
      };
    };
}
