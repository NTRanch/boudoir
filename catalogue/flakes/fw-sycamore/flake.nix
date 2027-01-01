{
  description = "Sycamore web app (fw-sycamore)";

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
        description = "Sycamore web app (fw-sycamore)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-sycamore";
        path = "catalogue/templates/fw-sycamore.json";
        revision = "cd8ce259e00b6e2aa79d7ebff6bf2e7de079ae201291228407433f315bf1bbc5";
        source = "Rust framework templates programme W2 - Sycamore lane (2026-12-12)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-sycamore";
        src = ../../templates;
        installPhase = ''
          cp fw-sycamore.json $out
        '';
      };
    };
}
