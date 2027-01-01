{
  description = "Relm4 desktop app (fw-relm4)";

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
        description = "Relm4 desktop app (fw-relm4)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-relm4";
        path = "catalogue/templates/fw-relm4.json";
        revision = "275ffa8e451e08d5c2b3c18ae6142780e06e729f6ce74da64ba74af6be38157c";
        source = "Rust framework templates programme W3 - Relm4 lane (2026-12-13)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-relm4";
        src = ../../templates;
        installPhase = ''
          cp fw-relm4.json $out
        '';
      };
    };
}
