{
  description = "Boudoir game-pattern template: competing-attention-interruption";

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
        description = "Boudoir game-pattern template: competing-attention-interruption";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "competing-attention-interruption";
        path = "catalogue/templates/competing-attention-interruption.json";
        revision = "22e8e8e2a8998f07589656b7d8536384628220dd35273b7c1c6227918f86319a";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from Lewd Girls, Leave Me Alone!";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-competing-attention-interruption";
        src = ../../templates;
        installPhase = ''
          cp competing-attention-interruption.json $out
        '';
      };
    };
}
