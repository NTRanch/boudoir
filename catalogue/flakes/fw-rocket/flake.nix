{
  description = "Rocket web service (fw-rocket)";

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
        description = "Rocket web service (fw-rocket)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-rocket";
        path = "catalogue/templates/fw-rocket.json";
        revision = "1bf83c4a34afb660a25f03f8e764374ea13fa7fdaf20a2915d2fc4b27aced31d";
        source = "Rust framework templates programme W1 - Rocket lane (2026-12-12)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-rocket";
        src = ../../templates;
        installPhase = ''
          cp fw-rocket.json $out
        '';
      };
    };
}
