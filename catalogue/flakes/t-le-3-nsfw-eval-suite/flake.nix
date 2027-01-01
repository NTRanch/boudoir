{
  description = "Boudoir harness template: t-le-3-nsfw-eval-suite";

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
        description = "Boudoir harness template: t-le-3-nsfw-eval-suite";
        family = "harness";
        format = "nsfw-eval-suite/1";
        license = "Apache-2.0";
        name = "t-le-3-nsfw-eval-suite";
        path = "catalogue/templates/t-le-3-nsfw-eval-suite.json";
        revision = "fe2e3aaa1e26248d47b89f2631f51ad0b50a67d5457fcc0a6d3fae748c56dcc4";
        source = "Harness Programme Phase 3 lane A (boudoir) — TEMPLATE-SPEC §§5/7 enrolment, 20261207";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-t-le-3-nsfw-eval-suite";
        src = ../../templates;
        installPhase = ''
          cp t-le-3-nsfw-eval-suite.json $out
        '';
      };
    };
}
