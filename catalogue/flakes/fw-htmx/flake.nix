{
  description = "Htmx 2.0.11 — framework template set (wannier cell)";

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
        description = "Htmx 2.0.11 — framework template set (wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-htmx";
        path = "catalogue/templates/fw-htmx.json";
        revision = "0c6f8f9d32afc61817290c61dbc69d00843c32ab6107f4b8b243387f8a2a374c";
        source = "JavaScript frameworks programme, Phases 2+3 Tranche 1 (Owner commission 2026-12-15): Phase 2 research verified against upstream sources, wannier cell build and gate battery (render, verify, frozen-lockfile install, build, test, lint, scip-typescript index), wannier catalogue enrolment, boudoir link-record enrolment";
        status = "enrolled";
        target = "https://github.com/qompassai/wannier";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-htmx";
        src = ../../templates;
        installPhase = ''
          cp fw-htmx.json $out
        '';
      };
    };
}
