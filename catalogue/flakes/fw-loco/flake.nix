{
  description = "Loco web service (fw-loco)";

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
        description = "Loco web service (fw-loco)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-loco";
        path = "catalogue/templates/fw-loco.json";
        revision = "3ca27809d9464853d286ec7b02301678727eb2f85827598bb7a1a5ed3cab7925";
        source = "Rust framework templates programme W1 - Loco lane (2026-12-12)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-loco";
        src = ../../templates;
        installPhase = ''
          cp fw-loco.json $out
        '';
      };
    };
}
