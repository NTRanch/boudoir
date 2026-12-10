{
  description = "Boudoir drama template: hypnosis2-drama-episode-template";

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
        description = "Boudoir drama template: hypnosis2-drama-episode-template";
        family = "drama";
        format = "hypnosis2-drama-format/1";
        license = "Apache-2.0";
        name = "hypnosis2-drama-episode-template";
        path = "catalogue/templates/hypnosis2-drama-episode-template.json";
        revision = "b82cbc6f4b8781bcbb09e24f43c944f95d224e0343745cf6f21c5714a5548428";
        source = "hypnosis2-dramaforge-1 (programme tranche T2)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-hypnosis2-drama-episode-template";
        src = ../../templates;
        installPhase = ''
          cp hypnosis2-drama-episode-template.json $out
        '';
      };
    };
}
