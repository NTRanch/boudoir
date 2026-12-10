{
  description = "Boudoir character-construction template: part-kit-template";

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
        description = "Boudoir character-construction template: part-kit-template";
        family = "character-construction";
        format = "part-kit-template/1";
        license = "Apache-2.0";
        name = "part-kit-template";
        path = "catalogue/templates/part-kit-template.json";
        revision = "57b4dc6e98bc987f441005dabaa916089979edadee10b00fff25dc1949c53327";
        source = "tooling tranche T4, game-character-re-studies 20261204 (Owner tooling build-out 2026-12-04 19:07 PT)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-part-kit-template";
        src = ../../templates;
        installPhase = ''
          cp part-kit-template.json $out
        '';
      };
    };
}
