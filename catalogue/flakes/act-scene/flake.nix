{
  description = "AURA 2: Lust of the Gods";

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
        description = "AURA 2: Lust of the Gods";
        family = "scene-template";
        format = "act-scene/1";
        license = "Apache-2.0";
        name = "act-scene";
        path = "catalogue/templates/act-scene.json";
        revision = "e82d6d3f6137663222d95efdc37c4e08aa14e1a4b27d390d9330d451cc93d265";
        source = "originals clean-room programme, game #22 (AURA 2: Lust of the Gods) harvest under Amendment #3 — sex-act motion grammar extracted from the holding's Spine scene skeletons (57 skeletons / 487 animations censused in the extraction seat); template spec of record in the game record §9.5";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-act-scene";
        src = ../../templates;
        installPhase = ''
          cp act-scene.json $out
        '';
      };
    };
}
