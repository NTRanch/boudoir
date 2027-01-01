{
  description = "Boudoir game-pattern template: confessional-cutaway-device";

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
        description = "Boudoir game-pattern template: confessional-cutaway-device";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "confessional-cutaway-device";
        path = "catalogue/templates/confessional-cutaway-device.json";
        revision = "1cd234fe142b25d741a1fdad3e3f82779617dd0e54ad73c55d74ef2c2d3990b4";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Futa Island: Last Man Filming";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-confessional-cutaway-device";
        src = ../../templates;
        installPhase = ''
          cp confessional-cutaway-device.json $out
        '';
      };
    };
}
