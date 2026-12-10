{
  description = "Boudoir harness template: t-game-3-nsfw-selftest";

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
        description = "Boudoir harness template: t-game-3-nsfw-selftest";
        family = "harness";
        format = "nsfw-game-selftest/1";
        license = "Apache-2.0";
        name = "t-game-3-nsfw-selftest";
        path = "catalogue/templates/t-game-3-nsfw-selftest.json";
        revision = "2737eb9febf53cd95adbfbf2bb22a7ff0216db6e2dc16895724b28b4fd51efd9";
        source = "Harness Programme Phase 3 lane A (boudoir) — TEMPLATE-SPEC §§5/7 enrolment, 20261207";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-t-game-3-nsfw-selftest";
        src = ../../templates;
        installPhase = ''
          cp t-game-3-nsfw-selftest.json $out
        '';
      };
    };
}
