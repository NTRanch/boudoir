{
  description = "Poem web service (fw-poem)";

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
        description = "Poem web service (fw-poem)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-poem";
        path = "catalogue/templates/fw-poem.json";
        revision = "c1385449e6129910b7a13553b63d74a19f80a56fcc5ac59975a6f0c292d61df6";
        source = "Rust framework templates programme W1 - Poem lane (2026-12-12)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-poem";
        src = ../../templates;
        installPhase = ''
          cp fw-poem.json $out
        '';
      };
    };
}
