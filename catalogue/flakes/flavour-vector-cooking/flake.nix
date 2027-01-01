{
  description = "Boudoir game-pattern template: flavour-vector-cooking";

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
        description = "Boudoir game-pattern template: flavour-vector-cooking";
        family = "game-pattern";
        format = "game-pattern-template/1";
        license = "Apache-2.0";
        name = "flavour-vector-cooking";
        path = "catalogue/templates/flavour-vector-cooking.json";
        revision = "d965daa8a19f07587f4f14fa08e8a0448c7c4b82686a9d9c897bf156823319d3";
        source = "AGW 2026 template harvest (Adult Games Week review 2026-12-01, phase-3 lane P3-1) — mechanism generalized from My Femboy Roommate";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-flavour-vector-cooking";
        src = ../../templates;
        installPhase = ''
          cp flavour-vector-cooking.json $out
        '';
      };
    };
}
