{
  description = "Boudoir game-pattern template: delegated-idle-branches";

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
        description = "Boudoir game-pattern template: delegated-idle-branches";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "delegated-idle-branches";
        path = "catalogue/templates/delegated-idle-branches.json";
        revision = "8380544642bc9bf959a870c641ce57f0b89ce5329dc360192617c128978b2b0b";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Dusk Pub";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-delegated-idle-branches";
        src = ../../templates;
        installPhase = ''
          cp delegated-idle-branches.json $out
        '';
      };
    };
}
