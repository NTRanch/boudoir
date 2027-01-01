{
  description = "Boudoir scene-template template: scene-template";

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
        description = "Boudoir scene-template template: scene-template";
        family = "scene-template";
        format = "scene-template/1";
        license = "Apache-2.0";
        name = "scene-template";
        path = "catalogue/templates/scene-template.json";
        revision = "fd222104153a83608af95f2c4e31b5d91bcd627f3c8427132c7d5a013b8a1c5d";
        source = "originals clean-room programme harvest (Amendment #3) — the sex-act motion grammars of games #22/#23, landed on Owner ruling 2026-12-05 (decision walk item 35)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-scene-template";
        src = ../../templates;
        installPhase = ''
          cp scene-template.json $out
        '';
      };
    };
}
