{
  description = "RTIC embedded task (fw-rtic)";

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
        description = "RTIC embedded task (fw-rtic)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-rtic";
        path = "catalogue/templates/fw-rtic.json";
        revision = "00bcb6634d0e3d1093f357b39f716f612ef3d718b2ed85636fdb1354a536c7a0";
        source = "Rust framework templates programme W4 - RTIC lane (2026-12-13)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-rtic";
        src = ../../templates;
        installPhase = ''
          cp fw-rtic.json $out
        '';
      };
    };
}
