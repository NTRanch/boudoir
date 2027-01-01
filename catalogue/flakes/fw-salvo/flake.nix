{
  description = "Salvo web service (fw-salvo)";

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
        description = "Salvo web service (fw-salvo)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-salvo";
        path = "catalogue/templates/fw-salvo.json";
        revision = "3ee0dcefb46ba5c5dca4006ca74a846cb09047ff73ac16278d871995e294e0bd";
        source = "Rust framework templates programme W1 - Salvo lane (2026-12-12)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-salvo";
        src = ../../templates;
        installPhase = ''
          cp fw-salvo.json $out
        '';
      };
    };
}
