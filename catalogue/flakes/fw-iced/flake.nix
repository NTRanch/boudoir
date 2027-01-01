{
  description = "Iced desktop app (fw-iced)";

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
        description = "Iced desktop app (fw-iced)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-iced";
        path = "catalogue/templates/fw-iced.json";
        revision = "51cdb7186640e17c8896e39be3048ae7a07e24c0ba6cb202ee807374d90ae49a";
        source = "Rust framework templates programme W3 - Iced lane (2026-12-13)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-iced";
        src = ../../templates;
        installPhase = ''
          cp fw-iced.json $out
        '';
      };
    };
}
