{
  description = "Boudoir game-pattern template: faction-points-social-app-gallery";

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
        description = "Boudoir game-pattern template: faction-points-social-app-gallery";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "faction-points-social-app-gallery";
        path = "catalogue/templates/faction-points-social-app-gallery.json";
        revision = "043e6c656eefe88f2f528ea6fd2ae626f58ca3003ad56a3aaade86005323ea2a";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Lust Academy Season 2";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-faction-points-social-app-gallery";
        src = ../../templates;
        installPhase = ''
          cp faction-points-social-app-gallery.json $out
        '';
      };
    };
}
