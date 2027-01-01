{
  description = "UniFFI bindings (fw-uniffi)";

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
        description = "UniFFI bindings (fw-uniffi)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-uniffi";
        path = "catalogue/templates/fw-uniffi.json";
        revision = "e34aa6612849bfc59519059e3daffc360046952e6f8a92a19985f99c341ebe58";
        source = "Rust framework templates programme W3 - UniFFI lane (2026-12-13)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-uniffi";
        src = ../../templates;
        installPhase = ''
          cp fw-uniffi.json $out
        '';
      };
    };
}
