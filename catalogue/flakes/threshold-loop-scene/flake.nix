{
  description = "BDSM Oasis";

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
        description = "BDSM Oasis";
        family = "scene-template";
        format = "threshold-loop-scene/1";
        license = "Apache-2.0";
        name = "threshold-loop-scene";
        path = "catalogue/templates/threshold-loop-scene.json";
        revision = "0463d856e222ea82bf7a8a5bf1403d51b771d5041a1c7e66ae5610e8a674079f";
        source = "originals clean-room programme, game #23 (BDSM Oasis) harvest under Amendment #3 — sex-act motion grammar extracted from the holding's Unity behaviour census (loop-clip families, animator-speed coupling, trigger thresholds, reaction ramp); template spec of record in the game record §9.5, reaction signal detail §9.6";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-threshold-loop-scene";
        src = ../../templates;
        installPhase = ''
          cp threshold-loop-scene.json $out
        '';
      };
    };
}
