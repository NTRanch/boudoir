{
  description = "Boudoir haptics template: game-declaration-structure";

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
        description = "Boudoir haptics template: game-declaration-structure";
        family = "haptics";
        format = "ache-game-declaration/1";
        license = "Apache-2.0";
        name = "game-declaration-structure";
        path = "catalogue/templates/game-declaration-structure.json";
        revision = "53b465973354c57db79fd339e03f03f96162c06e52516e63e77b53895ac9dca9";
        source = "openble-ache alignment G4 — game-declaration format landing";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-game-declaration-structure";
        src = ../../templates;
        installPhase = ''
          cp game-declaration-structure.json $out
        '';
      };
    };
}
