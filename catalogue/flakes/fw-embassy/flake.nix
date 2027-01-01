{
  description = "Embassy embedded-task app (fw-embassy)";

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
        description = "Embassy embedded-task app (fw-embassy)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-embassy";
        path = "catalogue/templates/fw-embassy.json";
        revision = "aa6f3b62c454b342b2a496e69f89f67017f261b764498145e6dcc7577d101d27";
        source = "Rust framework templates programme W4 - Embassy lane (2026-12-13)";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-embassy";
        src = ../../templates;
        installPhase = ''
          cp fw-embassy.json $out
        '';
      };
    };
}
