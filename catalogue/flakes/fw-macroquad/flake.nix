{
  description = "macroquad game loop (fw-macroquad)";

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
        description = "macroquad game loop (fw-macroquad)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-macroquad";
        path = "catalogue/templates/fw-macroquad.json";
        revision = "91cd827af61cb423d7f3c03756c0165027b44187d2c76f80010e62bdc9bdcbd1";
        source = "Rust framework templates programme W4 - Macroquad lane (2026-12-13)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-macroquad";
        src = ../../templates;
        installPhase = ''
          cp fw-macroquad.json $out
        '';
      };
    };
}
