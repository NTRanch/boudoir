{
  description = "clap CLI tool (fw-clap)";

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
        description = "clap CLI tool (fw-clap)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-clap";
        path = "catalogue/templates/fw-clap.json";
        revision = "6d4153f14e92b3c423ed190365aa8d71b3c86c91b0604666fed7557d89c91c15";
        source = "Rust framework templates programme W4 - clap lane (2026-12-13)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-clap";
        src = ../../templates;
        installPhase = ''
          cp fw-clap.json $out
        '';
      };
    };
}
