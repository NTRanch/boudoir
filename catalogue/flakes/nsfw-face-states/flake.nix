{
  description = "NSFW Face States — deterministic facial-feature specification";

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
        description = "NSFW Face States — deterministic facial-feature specification";
        family = "skill";
        format = "skill-record/1";
        license = "Apache-2.0";
        name = "nsfw-face-states";
        path = "catalogue/templates/nsfw-face-states.json";
        revision = "458c29b90679344b6ae93c391cf90178bfe9cd54e4c824b018b150283c5343cb";
        source = "estate skill census — boudoir cookbook fold";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-nsfw-face-states";
        src = ../../templates;
        installPhase = ''
          cp nsfw-face-states.json $out
        '';
      };
    };
}
