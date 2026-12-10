{
  description = "Boudoir clothing template: kaisa-outfit-cardigan-skirt";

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
        description = "Boudoir clothing template: kaisa-outfit-cardigan-skirt";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "kaisa-outfit-cardigan-skirt";
        path = "catalogue/templates/kaisa-outfit-cardigan-skirt.json";
        revision = "c5aac5c81a2bc2a0759a0d85c669ce31f920260aedbbce59bb5d78cea7bf17d8";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-kaisa-outfit-cardigan-skirt";
        src = ../../templates;
        installPhase = ''
          cp kaisa-outfit-cardigan-skirt.json $out
        '';
      };
    };
}
