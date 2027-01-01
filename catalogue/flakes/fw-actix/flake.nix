{
  description = "Actix web service (fw-actix)";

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
        description = "Actix web service (fw-actix)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-actix";
        path = "catalogue/templates/fw-actix.json";
        revision = "f1cc59f65d0f5a9308c7de5354a0b0fdd3f3f2277f36870565907d19c88662e6";
        source = "Rust framework templates programme W1 - Actix lane (2026-12-12)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-actix";
        src = ../../templates;
        installPhase = ''
          cp fw-actix.json $out
        '';
      };
    };
}
