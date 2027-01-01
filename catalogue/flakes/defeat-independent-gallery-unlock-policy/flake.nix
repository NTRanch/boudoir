{
  description = "Boudoir game-pattern template: defeat-independent-gallery-unlock-policy";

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
        description = "Boudoir game-pattern template: defeat-independent-gallery-unlock-policy";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "defeat-independent-gallery-unlock-policy";
        path = "catalogue/templates/defeat-independent-gallery-unlock-policy.json";
        revision = "18b128c369af6a11a600142692aa6949e3b2a4bfcd563d00b528394fe5f13da5";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Loop Queen";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-defeat-independent-gallery-unlock-policy";
        src = ../../templates;
        installPhase = ''
          cp defeat-independent-gallery-unlock-policy.json $out
        '';
      };
    };
}
