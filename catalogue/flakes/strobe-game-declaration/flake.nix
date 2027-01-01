{
  description = "Boudoir haptics template: strobe-game-declaration";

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
        description = "Boudoir haptics template: strobe-game-declaration";
        family = "haptics";
        format = "ache-game-declaration/1";
        license = "Apache-2.0";
        name = "strobe-game-declaration";
        path = "catalogue/templates/strobe-game-declaration.json";
        revision = "0f1982506f257e5573e4ab540d208a5177335b382a65efbdcfefb2ff1f1a95d7";
        source = "openble-ache alignment G4 — Strobe game declaration (operator config of record, G1)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-strobe-game-declaration";
        src = ../../templates;
        installPhase = ''
          cp strobe-game-declaration.json $out
        '';
      };
    };
}
