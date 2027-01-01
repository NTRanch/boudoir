{
  description = "Episode voice pass — resolve, render, cue, verify";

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
        description = "Episode voice pass — resolve, render, cue, verify";
        family = "cookbook";
        format = "cookbook/1";
        license = "Apache-2.0";
        name = "episode-voice-pass";
        path = "catalogue/templates/episode-voice-pass.json";
        revision = "8638c9306caeea15f8a3704e1ca54751e25d6ca0b5eb4a82092334ca8e8ec1f0";
        source = "boudoir cookbook fold (Owner ruling 2026-12-01)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-episode-voice-pass";
        src = ../../templates;
        installPhase = ''
          cp episode-voice-pass.json $out
        '';
      };
    };
}
