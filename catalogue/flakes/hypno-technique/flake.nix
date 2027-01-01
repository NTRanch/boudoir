{
  description = "Hypno Technique — subliminal authoring for Torogao";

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
        description = "Hypno Technique — subliminal authoring for Torogao";
        family = "skill";
        format = "skill-record/1";
        license = "Apache-2.0";
        name = "hypno-technique";
        path = "catalogue/templates/hypno-technique.json";
        revision = "e2ab07cad9e9696d84b06242515fe6b764ef1847deb4cbc419e2ebd40881230f";
        source = "estate skill census — boudoir cookbook fold";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-hypno-technique";
        src = ../../templates;
        installPhase = ''
          cp hypno-technique.json $out
        '';
      };
    };
}
