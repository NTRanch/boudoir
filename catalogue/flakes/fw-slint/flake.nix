{
  description = "Slint game shell (fw-slint)";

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
        description = "Slint game shell (fw-slint)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-slint";
        path = "catalogue/templates/fw-slint.json";
        revision = "634b2d59218b47a5cda76126c462500344211a1e117284c1cc035eca50b0a415";
        source = "Rust framework templates programme P1 - Slint exemplar lane (2026-12-12)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-slint";
        src = ../../templates;
        installPhase = ''
          cp fw-slint.json $out
        '';
      };
    };
}
