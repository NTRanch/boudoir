{
  description = "Hypnosis-corruption side-scroller - the pipeline validation cookbook";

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
        description = "Hypnosis-corruption side-scroller - the pipeline validation cookbook";
        family = "cookbook";
        format = "cookbook/1";
        license = "Apache-2.0";
        name = "hypnosis-corruption-sidescroller-pipeline";
        path = "catalogue/templates/hypnosis-corruption-sidescroller-pipeline.json";
        revision = "2775fbce00cd09fdb891a0076656b6229de1b70ba1b1c7104c4d00270f281996";
        source = "boudoir pipeline validation programme, TEMPLATE lane (Owner commission 2026-12-07)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-hypnosis-corruption-sidescroller-pipeline";
        src = ../../templates;
        installPhase = ''
          cp hypnosis-corruption-sidescroller-pipeline.json $out
        '';
      };
    };
}
