{
  description = "Alpine.js 3.17.6 — framework template set (wannier cell)";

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
        description = "Alpine.js 3.17.6 — framework template set (wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-alpine";
        path = "catalogue/templates/fw-alpine.json";
        revision = "1e86d48b699c57e4555c87ee908eaeb1394974a749e615b1ba729311dcc83b27";
        source = "JavaScript frameworks programme, Phases 2+3 Tranche 1 (Owner commission 2026-12-15): Phase 2 research verified against upstream sources, wannier cell build and gate battery (render, verify, frozen-lockfile install, build, test, lint, scip-typescript index), wannier catalogue enrolment, boudoir link-record enrolment";
        status = "enrolled";
        target = "https://github.com/qompassai/wannier";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-alpine";
        src = ../../templates;
        installPhase = ''
          cp fw-alpine.json $out
        '';
      };
    };
}
