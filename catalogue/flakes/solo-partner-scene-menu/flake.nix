{
  description = "Boudoir game-pattern template: solo-partner-scene-menu";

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
        description = "Boudoir game-pattern template: solo-partner-scene-menu";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "solo-partner-scene-menu";
        path = "catalogue/templates/solo-partner-scene-menu.json";
        revision = "2315d91ac62aae4a616a00ed24005cfda2ed977f935f8ffc8079514ce59f5564";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Super Naughty Maid 2";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-solo-partner-scene-menu";
        src = ../../templates;
        installPhase = ''
          cp solo-partner-scene-menu.json $out
        '';
      };
    };
}
