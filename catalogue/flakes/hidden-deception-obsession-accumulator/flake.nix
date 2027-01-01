{
  description = "Boudoir game-pattern template: hidden-deception-obsession-accumulator";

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
        description = "Boudoir game-pattern template: hidden-deception-obsession-accumulator";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "hidden-deception-obsession-accumulator";
        path = "catalogue/templates/hidden-deception-obsession-accumulator.json";
        revision = "5076c40227263af893ee6cafe5c39cfdab17edefe3b32f1d811893fc34730c3b";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from My Cuckqueen Girlfriend";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-hidden-deception-obsession-accumulator";
        src = ../../templates;
        installPhase = ''
          cp hidden-deception-obsession-accumulator.json $out
        '';
      };
    };
}
