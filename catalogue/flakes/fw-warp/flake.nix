{
  description = "Warp web service (fw-warp)";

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
        description = "Warp web service (fw-warp)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-warp";
        path = "catalogue/templates/fw-warp.json";
        revision = "654ecb672db6533344bcb6c43fd0012b14831cf813f35fdb1899cacfcee56cd2";
        source = "Rust framework templates programme W1 - Warp lane (2026-12-12)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-warp";
        src = ../../templates;
        installPhase = ''
          cp fw-warp.json $out
        '';
      };
    };
}
