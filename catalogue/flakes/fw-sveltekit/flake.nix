{
  description = "SvelteKit 3.5.3 — framework template set (wannier cell)";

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
        description = "SvelteKit 3.5.3 — framework template set (wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-sveltekit";
        path = "catalogue/templates/fw-sveltekit.json";
        revision = "d279e1c065819140cbc81f2ded49f5b30e95d6a3b7204db0a2115c5ab998b895";
        source = "JavaScript frameworks programme, Phases 2+3 Tranche 1 (Owner commission 2026-12-15): Phase 2 research verified against upstream sources, wannier cell build and gate battery (render, verify, frozen-lockfile install, build, test, lint, scip-typescript index), wannier catalogue enrolment, boudoir link-record enrolment";
        status = "enrolled";
        target = "https://github.com/qompassai/wannier";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-sveltekit";
        src = ../../templates;
        installPhase = ''
          cp fw-sveltekit.json $out
        '';
      };
    };
}
