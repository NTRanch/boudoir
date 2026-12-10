{
  description = "T-MQ-1 — Artefact Measurement Gate (ardor scaffold)";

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
        description = "T-MQ-1 — Artefact Measurement Gate (ardor scaffold)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "ardor-t-mq-1";
        path = "catalogue/templates/ardor-t-mq-1.json";
        revision = "073c425ffa3d99d1a001a52bb1c1e53a750e838f44a5e00c04a8f3be66d01395";
        source = "Harness Programme Phase 3 lane A (boudoir) — TEMPLATE-SPEC §§5/7 enrolment, 20261207";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-ardor-t-mq-1";
        src = ../../templates;
        installPhase = ''
          cp ardor-t-mq-1.json $out
        '';
      };
    };
}
