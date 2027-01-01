{
  description = "Axum web-service — framework template set (ardor scaffold + wannier cell)";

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
        description = "Axum web-service — framework template set (ardor scaffold + wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-axum";
        path = "catalogue/templates/fw-axum.json";
        revision = "f25b41bad4564e4ad7ea4092d25e37320ae0c37d450987ba03e6398322b2ea4e";
        source = "Rust framework templates programme, wave W1 Axum lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-axum skill, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-axum";
        src = ../../templates;
        installPhase = ''
          cp fw-axum.json $out
        '';
      };
    };
}
