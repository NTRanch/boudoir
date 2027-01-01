{
  description = "Boudoir character-spec template: keeper-portrait-extraction-sheet";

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
        description = "Boudoir character-spec template: keeper-portrait-extraction-sheet";
        family = "character-spec";
        format = "character-spec-template/1";
        license = "Apache-2.0";
        name = "keeper-portrait-extraction-sheet";
        path = "catalogue/templates/keeper-portrait-extraction-sheet.json";
        revision = "c3750a98da7d01d01e73be479b95ff1341a320ad13fb948b8371e7ec663f93fe";
        source = "keeper-portrait canon lane";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-keeper-portrait-extraction-sheet";
        src = ../../templates;
        installPhase = ''
          cp keeper-portrait-extraction-sheet.json $out
        '';
      };
    };
}
